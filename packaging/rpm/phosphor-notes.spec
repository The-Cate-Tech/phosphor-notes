# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Dennis Walter Godowsky
#
# RPM for RHEL 10 / Rocky 10 / AlmaLinux 10 and Fedora.
# Built offline from the vendored tarball, which carries this spec:
#   rpmbuild -ta phosphor-notes-0.1.1-vendored.tar.gz
# A package names the computer that built it; this says none.
%global _buildhost localhost
%global debug_package %{nil}
%global app_id io.github.the_cate_tech.PhosphorNotes

Name:           phosphor-notes
Version:        0.1.1
Release:        1%{?dist}
Summary:        Notes, checklists and sticky notes as plain files, with PIN locks
# The binary also contains Rust crates under these licences; see THIRD-PARTY.md.
License:        GPL-3.0-or-later AND MIT AND Apache-2.0 AND BSD-3-Clause AND Unicode-3.0 AND (MIT OR Apache-2.0) AND (MIT OR Unlicense) AND (BSD-2-Clause OR Apache-2.0 OR MIT) AND (Apache-2.0 OR GPL-2.0-only)
URL:            https://github.com/The-Cate-Tech/phosphor-notes
Source0:        %{url}/releases/download/v%{version}/%{name}-%{version}-vendored.tar.gz

BuildRequires:  rust >= 1.92
BuildRequires:  cargo
BuildRequires:  gcc
BuildRequires:  make
BuildRequires:  pkgconfig(gtk4) >= 4.14
BuildRequires:  pkgconfig(libadwaita-1) >= 1.5
BuildRequires:  desktop-file-utils
BuildRequires:  libappstream-glib

Requires:       gtk4 >= 4.14
Requires:       libadwaita >= 1.5
# GTK stops at start without it and doesn't ask for it.
Requires:       libglvnd-gles
Requires:       hicolor-icon-theme

%description
A notepad and sticky notes for everyday things. Notes are cards on a board and
plain Markdown files in Documents. Any note can be locked with a PIN, which
encrypts its text and photos. Reminders, labels, colors, search that forgives
typing mistakes. No account, no cloud, no telemetry, no network code.

%prep
%autosetup

%build
make CARGO_FLAGS="--frozen --offline"

%install
%make_install PREFIX=%{_prefix}
# %%license below installs these itself
rm -rf %{buildroot}%{_datadir}/licenses/phosphor-notes

%check
cargo test --release --frozen --offline
%{buildroot}%{_bindir}/phosphor-notes --selftest
desktop-file-validate %{buildroot}%{_datadir}/applications/%{app_id}.desktop
appstream-util validate-relax --nonet %{buildroot}%{_metainfodir}/%{app_id}.metainfo.xml

%files
%license LICENSE THIRD-PARTY.md TRADEMARKS.md
%doc README.md CHANGELOG.md DECISIONS.md PRIVACY.md docs/FORMAT.md
%{_bindir}/phosphor-notes
%{_datadir}/applications/%{app_id}.desktop
%{_metainfodir}/%{app_id}.metainfo.xml
%{_datadir}/icons/hicolor/*/apps/%{app_id}.*

%changelog
* Fri Jan 01 2027 Dennis Walter Godowsky - 0.1.1-1
- Check for updates gives a real answer

* Sun Dec 27 2026 Dennis Walter Godowsky - 0.1.0-1
- First release
