#ifndef EVENTCACHE_H
#define EVENTCACHE_H

#include <QObject>
#include <QString>
#include <QVariantList>
#include <QVariantMap>
#include <QtGlobal>

class ApiClient;
class JournalBridge;

class EventCache : public QObject
{
    Q_OBJECT
    Q_PROPERTY(bool fetching READ isFetching NOTIFY fetchingChanged)
public:
    EventCache(ApiClient* api, JournalBridge* journal, QObject* parent = nullptr);

    Q_INVOKABLE QVariantList events() const;
    Q_INVOKABLE QVariantMap get(const QString& eventId) const;
    Q_INVOKABLE QString eventIdForFind(qint64 timestamp, const QString& eventId = QString()) const;
    Q_INVOKABLE void fetch();
    Q_INVOKABLE bool isFetching() const;

signals:
    void fetchingChanged();
    void eventsChanged(const QVariantList& events);
    void fetchStarted();
    void fetchFinished();
    void fetchFailed(const QString& message);

private slots:
    void eventsLoaded(const QVariantMap& events);
    void requestFailed(const QString& operation, const QString& message, int status,
        const QString& playerId, const QString& creatureId);
    void fillJournal();

private:
    void reload();

    ApiClient* m_api;
    JournalBridge* m_journal;
    QVariantList m_events;
    bool m_fetching;
    bool m_filling;
};

#endif
