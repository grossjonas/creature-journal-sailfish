#ifndef JOURNALBRIDGE_H
#define JOURNALBRIDGE_H

#include <QObject>
#include <QByteArray>
#include <QString>
#include <QVariantList>
#include <QVariantMap>
#include <QtGlobal>
#include <cstddef>

extern "C" {
char* cj_journal_list(const char* path);
char* cj_journal_add_card(const char* path, const unsigned char* data, size_t length, const char* uid, int reads);
char* cj_journal_remove(const char* path, const char* id);
char* cj_journal_set_note(const char* path, const char* id, const char* note);
char* cj_journal_mark_discovery(const char* path, const char* id, const char* event_id, const char* status);
char* cj_card_from_ndef(const unsigned char* data, size_t length);
char* cj_creature_detail(const char* card);
char* cj_solve_altcha(const char* challenge);
char* cj_journal_update_player(const char* path, const char* update);
char* cj_journal_update_collections(const char* path, const char* update);
char* cj_journal_set_favourite(const char* path, const char* id, int favourite, int pending);
char* cj_journal_set_collections(const char* path, const char* id, const char* update);
char* cj_journal_join_team(const char* path, const char* card);
char* cj_journal_export(const char* path);
char* cj_journal_import(const char* path, const char* backup);
char* cj_journal_update_settings(const char* path, const char* update);
char* cj_collection_cache_read(const char* path);
char* cj_collection_cache_fetch(const char* path, const char* update);
char* cj_journal_in_collection(const char* path, const char* slug);
char* cj_journal_collection_cards(const char* path, const char* slug, const char* update);
char* cj_journal_note_collection(const char* path, const char* update);
char* cj_event_cache_list(const char* path);
char* cj_event_cache_get(const char* path, const char* event_id);
char* cj_event_cache_event_id_for_find(const char* path, long long timestamp, const char* event_id);
char* cj_event_cache_fetch(const char* path, const char* update);
char* cj_event_cache_fill_journal(const char* journal_path, const char* events_path);
void cj_free_string(char* pointer);
}

class JournalBridge : public QObject
{
    Q_OBJECT
public:
    explicit JournalBridge(QObject* parent = nullptr);

    Q_INVOKABLE QVariantList list() const;
    Q_INVOKABLE bool remove(const QString& id);
    Q_INVOKABLE QVariantMap setNote(const QString& id, const QString& note);
    Q_INVOKABLE QVariantMap saveCardPng(const QString& id, const QByteArray& data);

    QVariantMap addCard(const QByteArray& data, const QString& uid = QString(), int reads = -1);
    QVariantMap cardFromNdef(const QByteArray& data);
    QVariantMap creatureDetails(const QVariantMap& card) const;
    QVariantMap markDiscovery(const QString& id, const QString& eventId, const QString& status);
    QVariantMap solveAltcha(const QVariantMap& challenge);
    QVariantMap updatePlayer(const QVariantMap& fields);
    QVariantMap updateCollections(const QVariantList& refs);
    QVariantMap setFavourite(const QString& id, bool favourite, bool pending);
    QVariantMap setCollections(const QString& id, const QVariantList& refs);
    QVariantMap joinTeam(const QVariantMap& card);
    Q_INVOKABLE QVariantMap updateSettings(const QVariantMap& fields);
    Q_INVOKABLE QVariantMap exportJournal(const QString& directory);
    Q_INVOKABLE QVariantMap importJournal(const QString& filePath);
    QVariantMap player() const;
    Q_INVOKABLE QVariantMap settings() const;
    Q_INVOKABLE QVariantList collections() const;
    Q_INVOKABLE QVariantMap collectionCache() const;
    Q_INVOKABLE QVariantMap storeCollection(const QVariantMap& apiResponse);
    Q_INVOKABLE QVariantList inCollection(const QString& slug);
    Q_INVOKABLE QVariantList collectionCards(const QString& slug, const QVariantList& downloaded);
    Q_INVOKABLE QVariantMap noteCollection(const QVariantMap& collection);
    Q_INVOKABLE QVariantList eventCacheEvents() const;
    Q_INVOKABLE QVariantMap eventCacheGet(const QString& eventId) const;
    Q_INVOKABLE QString eventIdForFind(qint64 timestamp, const QString& eventId) const;
    Q_INVOKABLE QVariantMap storeEvents(const QVariantMap& apiResponse);
    Q_INVOKABLE QVariantMap fillEvents();

signals:
    void journalChanged();
    void settingsChanged(const QVariantMap& settings);

private:
    QVariantMap parseResponse(char* response) const;
    QVariantMap readSection(const QString& section) const;
    QString eventCachePath() const;

    QString m_journalPath;
};

#endif
