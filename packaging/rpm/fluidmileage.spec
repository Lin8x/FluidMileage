# COPR (Fedora) and OBS (openSUSE) spec. Repackages the official release tarball.
Name:           fluidmileage
Version:        @VERSION@
Release:        1%{?dist}
Summary:        Track work miles and get paid back
License:        Apache-2.0
URL:            https://github.com/Lin8x/FluidMileage
Packager:       Lin8x <lin8x.github@gmail.com>
Source0:        https://github.com/Lin8x/FluidMileage/releases/download/v%{version}/FluidMileage-linux-%{_arch}.tar.gz
ExclusiveArch:  x86_64 aarch64
%if 0%{?suse_version}
Requires:       libwebkit2gtk-4_1-0
%else
Requires:       webkit2gtk4.1
%endif
%global debug_package %{nil}

%description
FluidMileage keeps track of the places you drive for work, the miles between them, and the
money to ask back for, in any currency. Copy it, or export it to Excel and other formats.
Free, open source, with no account. Your data is encrypted on your own device.

%prep
%setup -q -n FluidMileage

%install
install -Dm755 fluidmileage %{buildroot}%{_bindir}/fluidmileage
install -Dm644 io.github.lin8x.fluidmileage.desktop %{buildroot}%{_datadir}/applications/io.github.lin8x.fluidmileage.desktop
install -Dm644 io.github.lin8x.fluidmileage.metainfo.xml %{buildroot}%{_datadir}/metainfo/io.github.lin8x.fluidmileage.metainfo.xml
mkdir -p %{buildroot}%{_datadir}/icons
cp -R icons/hicolor %{buildroot}%{_datadir}/icons/

%files
%license LICENSE
%{_bindir}/fluidmileage
%{_datadir}/applications/io.github.lin8x.fluidmileage.desktop
%{_datadir}/metainfo/io.github.lin8x.fluidmileage.metainfo.xml
%{_datadir}/icons/hicolor/*/apps/io.github.lin8x.fluidmileage*

%changelog
* @RPMDATE@ Lin8x <lin8x.github@gmail.com> - @VERSION@-1
- See https://github.com/Lin8x/FluidMileage/releases/tag/v@VERSION@
