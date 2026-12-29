Name:           creature-journal-sailfish
Summary:        Creature Journal for Sailfish OS
Version:        0.1.1
Release:        1
License:        GPL-3.0
URL:            https://github.com/grossjonas/creature-journal-sailfish
Source0:        %{name}-%{version}.tar.bz2

BuildRequires:  pkgconfig(Qt5Core)
BuildRequires:  pkgconfig(Qt5Qml)
BuildRequires:  pkgconfig(Qt5Quick)
BuildRequires:  pkgconfig(Qt5Network)
BuildRequires:  pkgconfig(Qt5DBus)
BuildRequires:  pkgconfig(sailfishapp)
BuildRequires:  desktop-file-utils
Requires:       sailfishsilica-qt5
Requires:       sailfish-components-pickers-qt5
Requires:       declarative-transferengine-qt5
Requires:       nfcd

%description
Native Sailfish OS port of Creature Journal.

%prep
%autosetup -n %{name}-%{version}

%build
%qmake5
%make_build

%check
desktop-file-validate creature-journal-sailfish.desktop

%install
%qmake5_install
mkdir -p %{buildroot}%{_datadir}/%{name}/translations
cp translations/*.qm %{buildroot}%{_datadir}/%{name}/translations/
mkdir -p %{buildroot}%{_datadir}/licenses/%{name}
cp LICENSE %{buildroot}%{_datadir}/licenses/%{name}/
mkdir -p %{buildroot}%{_datadir}/applications
cp creature-journal-sailfish.desktop %{buildroot}%{_datadir}/applications/
mkdir -p %{buildroot}%{_datadir}/icons/hicolor/86x86/apps
cp creature-journal-sailfish.png %{buildroot}%{_datadir}/icons/hicolor/86x86/apps/

%files
%license %{_datadir}/licenses/%{name}/LICENSE
%{_bindir}/%{name}
%{_datadir}/%{name}/qml
%{_datadir}/%{name}/translations
%{_datadir}/applications/%{name}.desktop
%{_datadir}/icons/hicolor/86x86/apps/%{name}.png
