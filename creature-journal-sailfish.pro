TARGET = creature-journal-sailfish

CONFIG += sailfishapp c++11
QT += network dbus

RUST_TARGET = aarch64-unknown-linux-gnu
RUST_MANIFEST = $$PWD/backend/Cargo.toml
RUST_LIB = $$PWD/backend/target/$$RUST_TARGET/release/libcreature_journal_core.a
!exists($$RUST_LIB) {
    system(cargo build --release --target $$RUST_TARGET --manifest-path $$RUST_MANIFEST)
}

SOURCES += \
    src/creature-journal-sailfish.cpp \
    src/journal_bridge.cpp \
    src/api_client.cpp \
    src/collection_cache.cpp \
    src/event_cache.cpp \
    src/nfc_scanner.cpp \
    src/player_service.cpp \
    src/sync_service.cpp

HEADERS += \
    src/api_client.h \
    src/collection_cache.h \
    src/event_cache.h \
    src/journal_bridge.h \
    src/nfc_scanner.h \
    src/player_service.h \
    src/sync_service.h

LIBS += $$RUST_LIB -ldl -lpthread -lm -lrt

TRANSLATIONS += \
    translations/creature-journal-sailfish_de.ts \
    translations/creature-journal-sailfish_en.ts
system(lrelease $$PWD/translations/creature-journal-sailfish_de.ts)
system(lrelease $$PWD/translations/creature-journal-sailfish_en.ts)

OTHER_FILES += assets/events.json \
    qml/creature-journal-sailfish.qml \
    qml/components/CreatureCard.qml \
    qml/components/CreatureCard.js \
    qml/components/CreatureLinks.js \
    qml/components/AlbumLogic.js \
    qml/components/AlbumRow.qml \
    qml/components/CardGridLayout.js \
    qml/components/CardFlow.qml \
    qml/components/SpritePreview.qml \
    qml/components/CardSizeButton.qml \
    qml/components/AppTabBar.qml \
    qml/components/Navigation.js \
    qml/pages/JournalPage.qml \
    qml/pages/OnboardingPage.qml \
    qml/pages/CreaturePage.qml \
    qml/pages/CollectionsPage.qml \
    qml/pages/CollectionDetailPage.qml \
    qml/pages/MorePage.qml \
    qml/pages/PlayerPage.qml \
    qml/pages/SettingsPage.qml \
    qml/cover/CoverPage.qml \
    translations/creature-journal-sailfish_de.ts \
    translations/creature-journal-sailfish_en.ts \
    rpm/creature-journal-sailfish.yaml \
    rpm/creature-journal-sailfish.spec \
    creature-journal-sailfish.desktop \
    creature-journal-sailfish.png
