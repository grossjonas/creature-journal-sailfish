#include <sailfishapp.h>

#include <QGuiApplication>
#include <QLocale>
#include <QQuickView>
#include <QQmlContext>
#include <QTranslator>

#include "api_client.h"
#include "collection_cache.h"
#include "event_cache.h"
#include "journal_bridge.h"
#include "nfc_scanner.h"
#include "player_service.h"
#include "sync_service.h"

int main(int argc, char* argv[])
{
    QGuiApplication* application = SailfishApp::application(argc, argv);
    QTranslator translator;
    const QString language = QLocale::system().language() == QLocale::German
        ? QStringLiteral("de")
        : QStringLiteral("en");
    if (translator.load(QStringLiteral("creature-journal-sailfish_") + language + QStringLiteral(".qm"),
            SailfishApp::pathTo(QStringLiteral("translations")).toLocalFile())) {
        application->installTranslator(&translator);
    }
    QQuickView* view = SailfishApp::createView();
    JournalBridge journal;
    ApiClient api;
    NfcScanner scanner(&journal);
    PlayerService playerService(&journal, &api);
    CollectionCache collectionCache(&api, &journal, &playerService);
    EventCache eventCache(&api, &journal);
    SyncService sync(&journal, &api, &playerService);
    view->rootContext()->setContextProperty(QStringLiteral("journalBridge"), &journal);
    view->rootContext()->setContextProperty(QStringLiteral("apiClient"), &api);
    view->rootContext()->setContextProperty(QStringLiteral("nfcScanner"), &scanner);
    view->rootContext()->setContextProperty(QStringLiteral("playerService"), &playerService);
    view->rootContext()->setContextProperty(QStringLiteral("collectionCache"), &collectionCache);
    view->rootContext()->setContextProperty(QStringLiteral("eventCache"), &eventCache);
    view->rootContext()->setContextProperty(QStringLiteral("syncService"), &sync);
    view->setSource(SailfishApp::pathTo(QStringLiteral("qml/creature-journal-sailfish.qml")));
    view->show();
    return application->exec();
}
