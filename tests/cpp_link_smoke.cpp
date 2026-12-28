#include "api_client.h"
#include "collection_cache.h"
#include "event_cache.h"
#include "journal_bridge.h"
#include "nfc_scanner.h"
#include "player_service.h"
#include "sync_service.h"

#include <QCoreApplication>
#include <QStandardPaths>

int main(int argc, char** argv)
{
    QCoreApplication application(argc, argv);
    QStandardPaths::setTestModeEnabled(true);
    JournalBridge journal;
    ApiClient api;
    NfcScanner scanner(&journal);
    PlayerService player(&journal, &api);
    CollectionCache collections(&api, &journal, &player);
    EventCache events(&api, &journal);
    SyncService sync(&journal, &api, &player);
    return 0;
}
