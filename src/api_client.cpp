#include "api_client.h"

#include <QJsonDocument>
#include <QJsonObject>
#include <QNetworkRequest>
#include <QTimer>
#include <memory>

namespace {
QString encoded(const QString& value)
{
    return QString::fromLatin1(QUrl::toPercentEncoding(value));
}

QUrl apiUrl(const QString& path)
{
    return QUrl(QStringLiteral("https://creaturecards.de/api") + path);
}

int statusOf(QNetworkReply* reply)
{
    return reply->attribute(QNetworkRequest::HttpStatusCodeAttribute).toInt();
}

QByteArray replyData(QNetworkReply* reply)
{
    return reply->isReadable() ? reply->readAll() : QByteArray();
}
}

ApiClient::ApiClient(QObject* parent)
    : QObject(parent), m_network(new QNetworkAccessManager(this))
{
}

void ApiClient::send(QNetworkAccessManager::Operation operation, const QUrl& url,
    const QByteArray& body, const QString& key, std::function<void(QNetworkReply*)> handler)
{
    QNetworkRequest request(url);
    if (!key.isEmpty()) {
        request.setRawHeader("Authorization", "Bearer " + key.toUtf8());
    }
    if (!body.isEmpty()) {
        request.setHeader(QNetworkRequest::ContentTypeHeader, QStringLiteral("application/json"));
    }
    QNetworkReply* reply = nullptr;
    switch (operation) {
    case QNetworkAccessManager::GetOperation:
        reply = m_network->get(request);
        break;
    case QNetworkAccessManager::PostOperation:
        reply = m_network->post(request, body);
        break;
    case QNetworkAccessManager::PutOperation:
        reply = m_network->put(request, body);
        break;
    default:
        return;
    }
    QTimer* timeout = new QTimer(reply);
    timeout->setSingleShot(true);
    timeout->setInterval(10000);
    connect(timeout, &QTimer::timeout, reply, [reply]() {
        reply->setProperty("cj_timed_out", true);
        reply->abort();
    });
    const auto completed = std::make_shared<bool>(false);
    const auto complete = [reply, handler, timeout, completed]() {
        if (*completed) {
            return;
        }
        *completed = true;
        timeout->stop();
        handler(reply);
        reply->deleteLater();
    };
    connect(reply, &QNetworkReply::finished, this, [complete]() { complete(); });
    timeout->start();
    if (reply->isFinished()) {
        complete();
    }
}

QString ApiClient::errorMessage(const QByteArray& data, const QString& fallback) const
{
    const QJsonDocument document = QJsonDocument::fromJson(data);
    if (document.isObject()) {
        const QJsonObject object = document.object();
        const QString error = object.value(QStringLiteral("error")).toString();
        if (!error.isEmpty()) {
            return error;
        }
        const QString message = object.value(QStringLiteral("message")).toString();
        if (!message.isEmpty()) {
            return message;
        }
    } else if (!data.trimmed().isEmpty()) {
        return QString::fromUtf8(data.trimmed());
    }
    return fallback;
}

QVariantMap ApiClient::errorDetails(const QString& message, const QByteArray& data, int status,
    const QString& playerId, const QString& creatureId) const
{
    QVariantMap details;
    details.insert(QStringLiteral("message"), message);
    details.insert(QStringLiteral("status"), status);
    details.insert(QStringLiteral("player_id"), playerId);
    details.insert(QStringLiteral("creature_id"), creatureId);
    details.insert(QStringLiteral("offline"), status == 0);
    const QJsonDocument document = QJsonDocument::fromJson(data);
    if (document.isObject()) {
        const QJsonObject object = document.object();
        if (object.value(QStringLiteral("error")).isString()) {
            details.insert(QStringLiteral("error"), object.value(QStringLiteral("error")).toString());
        }
        if (object.value(QStringLiteral("message")).isString()) {
            details.insert(QStringLiteral("server_message"), object.value(QStringLiteral("message")).toString());
        }
        if (object.value(QStringLiteral("event_id")).isString()) {
            details.insert(QStringLiteral("event_id"), object.value(QStringLiteral("event_id")).toString());
        }
    }
    return details;
}

void ApiClient::failWithData(const QString& operation, const QByteArray& data, const QString& fallback,
    int status, const QString& playerId, const QString& creatureId)
{
    const QString message = errorMessage(data, fallback);
    emit requestFailed(message);
    emit requestFailedFor(operation, message, status, playerId, creatureId);
    emit requestFailedDetailed(operation,
        errorDetails(message, data, status, playerId, creatureId));
}

void ApiClient::fail(QNetworkReply* reply, const QString& operation, const QString& playerId,
    const QString& creatureId)
{
    const bool timedOut = reply->property("cj_timed_out").toBool();
    const QString fallback = timedOut ? QStringLiteral("TIMEOUT") : reply->errorString();
    const QByteArray data = timedOut ? QByteArray() : replyData(reply);
    const int status = timedOut ? 0 : statusOf(reply);
    failWithData(operation, data, fallback, status, playerId, creatureId);
}

void ApiClient::failMessage(const QString& operation, const QString& message, int status,
    const QString& playerId, const QString& creatureId)
{
    emit requestFailed(message);
    emit requestFailedFor(operation, message, status, playerId, creatureId);
    emit requestFailedDetailed(operation,
        errorDetails(message, QByteArray(), status, playerId, creatureId));
}

void ApiClient::getCollection(const QString& slug)
{
    send(QNetworkAccessManager::GetOperation, apiUrl(QStringLiteral("/collection/") + encoded(slug)),
        QByteArray(), QString(), [this, slug](QNetworkReply* reply) {
            if (reply->error() != QNetworkReply::NoError) {
                fail(reply, QStringLiteral("getCollection"));
                return;
            }
            const QJsonDocument document = QJsonDocument::fromJson(replyData(reply));
            if (!document.isObject()) {
                failMessage(QStringLiteral("getCollection"), QStringLiteral("Invalid collection response"),
                    statusOf(reply));
                return;
            }
            const QVariantMap collection = document.object().toVariantMap();
            emit collectionLoaded(collection);
            emit collectionLoadedFor(slug, collection);
        });
}

void ApiClient::getChallenge()
{
    send(QNetworkAccessManager::GetOperation, apiUrl(QStringLiteral("/challenge")), QByteArray(), QString(),
        [this](QNetworkReply* reply) {
            if (reply->error() != QNetworkReply::NoError) {
                fail(reply, QStringLiteral("getChallenge"));
                return;
            }
            const QJsonDocument document = QJsonDocument::fromJson(replyData(reply));
            if (!document.isObject()) {
                failMessage(QStringLiteral("getChallenge"), QStringLiteral("Invalid challenge response"),
                    statusOf(reply));
                return;
            }
            emit challengeLoaded(document.object().toVariantMap());
        });
}

void ApiClient::newPlayer(const QString& altcha)
{
    QJsonObject body;
    body.insert(QStringLiteral("altcha"), altcha);
    send(QNetworkAccessManager::PostOperation, apiUrl(QStringLiteral("/newPlayer")),
        QJsonDocument(body).toJson(QJsonDocument::Compact), QString(), [this](QNetworkReply* reply) {
            if (reply->error() != QNetworkReply::NoError) {
                fail(reply, QStringLiteral("newPlayer"));
                return;
            }
            const QJsonDocument document = QJsonDocument::fromJson(replyData(reply));
            if (!document.isObject()) {
                failMessage(QStringLiteral("newPlayer"), QStringLiteral("Invalid registration response"),
                    statusOf(reply));
                return;
            }
            emit playerRegistered(document.object().toVariantMap());
        });
}

void ApiClient::getPlayer(const QString& playerId, const QString& key)
{
    const QString path = QStringLiteral("/player/") + encoded(playerId);
    send(QNetworkAccessManager::GetOperation, apiUrl(path), QByteArray(), key,
        [this, playerId](QNetworkReply* reply) {
            if (reply->error() != QNetworkReply::NoError) {
                fail(reply, QStringLiteral("getPlayer"), playerId);
                return;
            }
            const QJsonDocument document = QJsonDocument::fromJson(replyData(reply));
            if (!document.isObject()) {
                failMessage(QStringLiteral("getPlayer"), QStringLiteral("Invalid player response"),
                    statusOf(reply), playerId);
                return;
            }
            emit playerInfoLoaded(document.object().toVariantMap(), playerId);
        });
}

void ApiClient::rename(const QString& playerId, const QString& key, const QString& username)
{
    QJsonObject body;
    body.insert(QStringLiteral("username"), username);
    const QString path = QStringLiteral("/player/") + encoded(playerId) + QStringLiteral("/rename");
    send(QNetworkAccessManager::PostOperation, apiUrl(path),
        QJsonDocument(body).toJson(QJsonDocument::Compact), key, [this, playerId](QNetworkReply* reply) {
            if (reply->error() != QNetworkReply::NoError) {
                fail(reply, QStringLiteral("rename"), playerId);
                return;
            }
            const QJsonDocument document = QJsonDocument::fromJson(replyData(reply));
            if (!document.isObject() || !document.object().value(QStringLiteral("username")).isString()) {
                failMessage(QStringLiteral("rename"), QStringLiteral("Invalid rename response"),
                    statusOf(reply), playerId);
                return;
            }
            emit usernameRenamed(document.object().value(QStringLiteral("username")).toString(), playerId);
        });
}

void ApiClient::linkJournal(const QString& playerId, const QString& key, const QString& journalId)
{
    QJsonObject body;
    body.insert(QStringLiteral("journal_id"), journalId);
    const QString path = QStringLiteral("/player/") + encoded(playerId) + QStringLiteral("/linkJournal");
    send(QNetworkAccessManager::PostOperation, apiUrl(path),
        QJsonDocument(body).toJson(QJsonDocument::Compact), key, [this, playerId](QNetworkReply* reply) {
            const QByteArray data = replyData(reply);
            const QJsonDocument document = QJsonDocument::fromJson(data);
            const QVariantMap result = document.isObject() ? document.object().toVariantMap() : QVariantMap();
            const QString error = result.value(QStringLiteral("error")).toString();
            if (error == QStringLiteral("JOURNAL_ALREADY_LINKED") || error == QStringLiteral("JOURNAL_CLAIMED")) {
                QVariantMap replyMap = result;
                replyMap.insert(QStringLiteral("nonfatal"), true);
                emit journalLinked(replyMap, playerId);
                return;
            }
            if (reply->error() != QNetworkReply::NoError) {
                failWithData(QStringLiteral("linkJournal"), data, reply->errorString(), statusOf(reply),
                    playerId, QString());
                return;
            }
            if (!document.isObject()) {
                failMessage(QStringLiteral("linkJournal"), QStringLiteral("Invalid journal link response"),
                    statusOf(reply), playerId);
                return;
            }
            emit journalLinked(result, playerId);
        });
}

void ApiClient::setFavourite(const QString& playerId, const QString& key, const QString& creatureId,
    bool favourite)
{
    QJsonObject body;
    body.insert(QStringLiteral("favourite"), favourite);
    const QString path = QStringLiteral("/player/") + encoded(playerId) + QStringLiteral("/favourites/")
        + encoded(creatureId);
    send(QNetworkAccessManager::PutOperation, apiUrl(path),
        QJsonDocument(body).toJson(QJsonDocument::Compact), key,
        [this, playerId, creatureId](QNetworkReply* reply) {
            const QByteArray data = replyData(reply);
            if (reply->error() != QNetworkReply::NoError) {
                failWithData(QStringLiteral("setFavourite"), data, reply->errorString(), statusOf(reply),
                    playerId, creatureId);
                return;
            }
            const QJsonDocument document = QJsonDocument::fromJson(data);
            if (!document.isObject()) {
                failMessage(QStringLiteral("setFavourite"), QStringLiteral("Invalid favourite response"),
                    statusOf(reply), playerId, creatureId);
                return;
            }
            emit favouriteChanged(creatureId, document.object().toVariantMap(), playerId);
        });
}

void ApiClient::getEvents()
{
    send(QNetworkAccessManager::GetOperation, apiUrl(QStringLiteral("/events")), QByteArray(), QString(),
        [this](QNetworkReply* reply) {
            if (reply->error() != QNetworkReply::NoError) {
                fail(reply, QStringLiteral("getEvents"));
                return;
            }
            const QJsonDocument document = QJsonDocument::fromJson(replyData(reply));
            if (!document.isObject()) {
                failMessage(QStringLiteral("getEvents"), QStringLiteral("Invalid events response"),
                    statusOf(reply));
                return;
            }
            emit eventsLoaded(document.object().toVariantMap());
        });
}

void ApiClient::getCardPng(const QString& creatureId)
{
    const QString path = QStringLiteral("/creature/") + encoded(creatureId) + QStringLiteral("/cardpng");
    send(QNetworkAccessManager::GetOperation, apiUrl(path), QByteArray(), QString(),
        [this, creatureId](QNetworkReply* reply) {
            if (reply->error() != QNetworkReply::NoError) {
                fail(reply, QStringLiteral("getCardPng"), QString(), creatureId);
                return;
            }
            emit cardPngReady(creatureId, replyData(reply));
        });
}

void ApiClient::discover(const QString& playerId, const QString& key, const QString& creatureId,
    const QString& secret, const QString& uid, int readCount, qint64 scanTime)
{
    discoverRequest(playerId, key, creatureId, secret, uid, readCount, scanTime, false);
}

void ApiClient::discoverTeam(const QString& playerId, const QString& key, const QString& creatureId,
    const QString& secret, const QString& uid, int readCount, qint64 scanTime)
{
    discoverRequest(playerId, key, creatureId, secret, uid, readCount, scanTime, true);
}

void ApiClient::discoverRequest(const QString& playerId, const QString& key, const QString& creatureId,
    const QString& secret, const QString& uid, int readCount, qint64 scanTime, bool team)
{
    QJsonObject body;
    body.insert(QStringLiteral("secret"), secret);
    if (!uid.isEmpty()) {
        body.insert(QStringLiteral("uid"), uid);
    }
    if (readCount >= 0) {
        body.insert(QStringLiteral("read_count"), readCount);
    }
    if (scanTime > 0) {
        body.insert(QStringLiteral("scan_time"), scanTime);
    }
    const QString path = QStringLiteral("/player/") + encoded(playerId) + QStringLiteral("/discover/")
        + encoded(creatureId);
    const QString operation = team ? QStringLiteral("discoverTeam") : QStringLiteral("discover");
    send(QNetworkAccessManager::PostOperation, apiUrl(path),
        QJsonDocument(body).toJson(QJsonDocument::Compact), key,
        [this, team, operation, playerId, creatureId](QNetworkReply* reply) {
            const QByteArray data = replyData(reply);
            const QJsonDocument document = QJsonDocument::fromJson(data);
            QVariantMap result = document.isObject() ? document.object().toVariantMap() : QVariantMap();
            const int status = statusOf(reply);
            if (status == 409) {
                if (!document.isObject()) {
                    failMessage(operation, QStringLiteral("Invalid discovery response"), status,
                        playerId, creatureId);
                    return;
                }
                result.insert(QStringLiteral("alreadyCounted"), true);
                if (team) {
                    emit teamDiscoveryFinished(result, playerId, creatureId);
                } else {
                    emit discoveryFinished(result, playerId, creatureId);
                }
                return;
            }
            if (reply->error() != QNetworkReply::NoError) {
                failWithData(operation, data, reply->errorString(), status, playerId, creatureId);
                return;
            }
            if (!document.isObject()) {
                failMessage(operation, QStringLiteral("Invalid discovery response"), status, playerId, creatureId);
                return;
            }
            if (team) {
                emit teamDiscoveryFinished(result, playerId, creatureId);
            } else {
                emit discoveryFinished(result, playerId, creatureId);
            }
        });
}
