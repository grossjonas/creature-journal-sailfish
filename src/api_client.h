#ifndef APICLIENT_H
#define APICLIENT_H

#include <QObject>
#include <QByteArray>
#include <QNetworkAccessManager>
#include <QNetworkReply>
#include <QString>
#include <QUrl>
#include <QVariantMap>
#include <functional>

class ApiClient : public QObject
{
    Q_OBJECT
public:
    explicit ApiClient(QObject* parent = nullptr);

    Q_INVOKABLE void getCollection(const QString& slug);
    Q_INVOKABLE void getChallenge();
    Q_INVOKABLE void newPlayer(const QString& altcha);
    Q_INVOKABLE void getPlayer(const QString& playerId, const QString& key);
    Q_INVOKABLE void rename(const QString& playerId, const QString& key, const QString& username);
    Q_INVOKABLE void linkJournal(const QString& playerId, const QString& key, const QString& journalId);
    Q_INVOKABLE void setFavourite(const QString& playerId, const QString& key, const QString& creatureId,
        bool favourite);
    Q_INVOKABLE void getEvents();
    Q_INVOKABLE void getCardPng(const QString& creatureId);
    Q_INVOKABLE void discover(const QString& playerId, const QString& key, const QString& creatureId,
        const QString& secret, const QString& uid = QString(), int readCount = -1, qint64 scanTime = 0);
    Q_INVOKABLE void discoverTeam(const QString& playerId, const QString& key, const QString& creatureId,
        const QString& secret, const QString& uid = QString(), int readCount = -1, qint64 scanTime = 0);

signals:
    void collectionLoaded(const QVariantMap& collection);
    void collectionLoadedFor(const QString& slug, const QVariantMap& collection);
    void challengeLoaded(const QVariantMap& challenge);
    void playerRegistered(const QVariantMap& reply);
    void playerInfoLoaded(const QVariantMap& info, const QString& playerId);
    void usernameRenamed(const QString& username, const QString& playerId);
    void journalLinked(const QVariantMap& reply, const QString& playerId);
    void favouriteChanged(const QString& creatureId, const QVariantMap& reply, const QString& playerId);
    void eventsLoaded(const QVariantMap& events);
    void cardPngReady(const QString& creatureId, const QByteArray& data);
    void discoveryFinished(const QVariantMap& reply, const QString& playerId, const QString& creatureId);
    void teamDiscoveryFinished(const QVariantMap& reply, const QString& playerId, const QString& creatureId);
    void requestFailed(const QString& message);
    void requestFailedFor(const QString& operation, const QString& message, int status,
        const QString& playerId, const QString& creatureId);
    void requestFailedDetailed(const QString& operation, const QVariantMap& error);

private:
    void send(QNetworkAccessManager::Operation operation, const QUrl& url, const QByteArray& body,
        const QString& key, std::function<void(QNetworkReply*)> handler);
    void discoverRequest(const QString& playerId, const QString& key, const QString& creatureId,
        const QString& secret, const QString& uid, int readCount, qint64 scanTime, bool team);
    void fail(QNetworkReply* reply, const QString& operation, const QString& playerId = QString(),
        const QString& creatureId = QString());
    void failWithData(const QString& operation, const QByteArray& data, const QString& fallback, int status,
        const QString& playerId, const QString& creatureId);
    void failMessage(const QString& operation, const QString& message, int status,
        const QString& playerId = QString(), const QString& creatureId = QString());
    QString errorMessage(const QByteArray& data, const QString& fallback) const;
    QVariantMap errorDetails(const QString& message, const QByteArray& data, int status,
        const QString& playerId, const QString& creatureId) const;

    QNetworkAccessManager* m_network;
};

#endif
