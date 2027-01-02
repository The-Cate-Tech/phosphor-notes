// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! "Open as a document" (DECISIONS D24, D40): the note as an OpenDocument Text
//! file. An .odt is a zip of XML files; they are small, so nothing is compressed
//! and no zip library is needed.

use crate::note::{Block, Note};
use crate::rich;

fn xml(s: &str) -> String {
    let mut out = String::new();
    let mut spaces = 0;
    let flush = |out: &mut String, n: usize| match n {
        0 => {}
        1 => out.push(' '),
        n => out.push_str(&format!(" <text:s text:c=\"{}\"/>", n - 1)),
    };
    for c in s.chars() {
        if c == ' ' {
            spaces += 1;
            continue;
        }
        flush(&mut out, spaces);
        spaces = 0;
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' => out.push_str("<text:tab/>"),
            c if c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}') => {}
            c => out.push(c),
        }
    }
    flush(&mut out, spaces);
    out
}

/// `photos`: (file name, bytes, width, height in pixels), in the note's order.
pub fn write(n: &Note, photos: &[(String, Vec<u8>, i32, i32)]) -> Vec<u8> {
    let mut styles = String::new();
    for k in 1..8 {
        let mut p = String::new();
        if k & 1 != 0 {
            p.push_str(" fo:font-weight=\"bold\"");
        }
        if k & 2 != 0 {
            p.push_str(" fo:font-style=\"italic\"");
        }
        if k & 4 != 0 {
            p.push_str(" style:text-underline-style=\"solid\" style:text-underline-width=\"auto\"");
        }
        styles.push_str(&format!("<style:style style:name=\"T{k}\" style:family=\"text\"><style:text-properties{p}/></style:style>"));
    }
    styles.push_str("<style:style style:name=\"Done\" style:family=\"text\"><style:text-properties style:text-line-through-style=\"solid\" fo:color=\"#666666\"/></style:style>");
    styles.push_str("<style:style style:name=\"Pic\" style:family=\"graphic\"><style:graphic-properties text:anchor-type=\"paragraph\"/></style:style>");
    let mut body = String::new();
    if !n.title.is_empty() {
        body.push_str(&format!(
            "<text:p text:style-name=\"Title\">{}</text:p>",
            xml(&n.title)
        ));
    }
    for b in &n.blocks {
        match b {
            Block::Text(t) => {
                for l in rich::parse(t) {
                    let runs: String = l
                        .runs
                        .iter()
                        .map(|(s, st)| {
                            match u8::from(st.bold)
                                | u8::from(st.italic) << 1
                                | u8::from(st.under) << 2
                            {
                                0 => xml(s),
                                k => format!(
                                    "<text:span text:style-name=\"T{k}\">{}</text:span>",
                                    xml(s)
                                ),
                            }
                        })
                        .collect();
                    body.push_str(&match l.heading {
                        0 => format!("<text:p text:style-name=\"Standard\">{runs}</text:p>"),
                        h => format!("<text:h text:style-name=\"Heading_20_{h}\" text:outline-level=\"{h}\">{runs}</text:h>"),
                    });
                }
            }
            Block::List(l) => {
                for i in l {
                    let t = xml(&i.text);
                    body.push_str(&if i.done {
                        format!("<text:p text:style-name=\"Standard\">☑ <text:span text:style-name=\"Done\">{t}</text:span></text:p>")
                    } else {
                        format!("<text:p text:style-name=\"Standard\">☐ {t}</text:p>")
                    });
                }
            }
        }
    }
    for (name, _, w, h) in photos {
        let wide = (*w as f64 / 96.0 * 2.54).min(16.0);
        let tall = wide * *h as f64 / (*w).max(1) as f64;
        body.push_str(&format!("<text:p text:style-name=\"Standard\"><draw:frame draw:style-name=\"Pic\" svg:width=\"{wide:.2}cm\" svg:height=\"{tall:.2}cm\"><draw:image xlink:href=\"Pictures/{name}\" xlink:type=\"simple\"/></draw:frame></text:p>"));
    }
    let ns = "xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" xmlns:draw=\"urn:oasis:names:tc:opendocument:xmlns:drawing:1.0\" xmlns:svg=\"urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0\" xmlns:fo=\"urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" office:version=\"1.3\"";
    let head = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";
    let content = format!("{head}<office:document-content {ns}><office:automatic-styles>{styles}</office:automatic-styles><office:body><office:text>{body}</office:text></office:body></office:document-content>");
    let para = |name: &str, shown: &str, size: u8| {
        format!("<style:style style:name=\"{name}\" style:display-name=\"{shown}\" style:family=\"paragraph\" style:parent-style-name=\"Standard\" style:next-style-name=\"Standard\"><style:paragraph-properties fo:margin-top=\"0.3cm\" fo:margin-bottom=\"0.2cm\"/><style:text-properties fo:font-size=\"{size}pt\" fo:font-weight=\"bold\"/></style:style>")
    };
    let styles = format!(
        "{head}<office:document-styles {ns}><office:styles><style:style style:name=\"Standard\" style:family=\"paragraph\"/>{}{}{}</office:styles></office:document-styles>",
        para("Title", "Title", 22),
        para("Heading_20_1", "Heading 1", 17),
        para("Heading_20_2", "Heading 2", 14)
    );
    let entry = |path: &str, kind: &str| {
        format!(
            "<manifest:file-entry manifest:full-path=\"{path}\" manifest:media-type=\"{kind}\"/>"
        )
    };
    let kind = "application/vnd.oasis.opendocument.text";
    let mut manifest = format!("{head}<manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.3\">{}{}{}", entry("/", kind), entry("content.xml", "text/xml"), entry("styles.xml", "text/xml"));
    for (name, ..) in photos {
        let ext = name.rsplit('.').next().unwrap_or("");
        manifest.push_str(&entry(
            &format!("Pictures/{name}"),
            &format!("image/{}", if ext == "jpg" { "jpeg" } else { ext }),
        ));
    }
    manifest.push_str("</manifest:manifest>");
    // "mimetype" has to be the first file, stored, for the document to be recognised.
    let mut files: Vec<(String, &[u8])> = vec![
        ("mimetype".into(), kind.as_bytes()),
        ("content.xml".into(), content.as_bytes()),
        ("styles.xml".into(), styles.as_bytes()),
        ("META-INF/manifest.xml".into(), manifest.as_bytes()),
    ];
    files.extend(
        photos
            .iter()
            .map(|(n, b, ..)| (format!("Pictures/{n}"), b.as_slice())),
    );
    zip(&files)
}

fn crc(data: &[u8]) -> u32 {
    !data.iter().fold(!0u32, |mut c, b| {
        c ^= *b as u32;
        for _ in 0..8 {
            c = (c >> 1) ^ (0xEDB8_8320 & (c & 1).wrapping_neg());
        }
        c
    })
}

fn zip(files: &[(String, &[u8])]) -> Vec<u8> {
    let (mut out, mut dir) = (vec![], vec![]);
    for (name, data) in files {
        let at = out.len() as u32;
        let mut h = vec![];
        for v in [20u16, 0x0800, 0, 0, 0x21] {
            h.extend(v.to_le_bytes()); // version, UTF-8 names, stored, no time, 1980-01-01
        }
        for v in [crc(data), data.len() as u32, data.len() as u32] {
            h.extend(v.to_le_bytes());
        }
        h.extend((name.len() as u16).to_le_bytes());
        h.extend(0u16.to_le_bytes());
        out.extend(b"PK\x03\x04");
        out.extend(&h);
        out.extend(name.as_bytes());
        out.extend(*data);
        dir.extend(b"PK\x01\x02\x14\x00");
        dir.extend(&h);
        dir.extend([0u8; 10]);
        dir.extend(at.to_le_bytes());
        dir.extend(name.as_bytes());
    }
    let at = out.len() as u32;
    out.extend(&dir);
    out.extend(b"PK\x05\x06\0\0\0\0");
    for _ in 0..2 {
        out.extend((files.len() as u16).to_le_bytes());
    }
    out.extend((dir.len() as u32).to_le_bytes());
    out.extend(at.to_le_bytes());
    out.extend([0, 0]);
    out
}
