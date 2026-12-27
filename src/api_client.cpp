#include "api_client.h"

#include <QJsonDocument>
#include <QJsonObject>
#include <QNetworkRequest>
#include <QUrl>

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
    QNetworkReply* reply = operation == QNetworkAccessManager::GetOperation
        ? m_network->get(request)
        : m_network->post(request, body);
    connect(reply, &QNetworkReply::finished, this, [this, reply, handler]() {
        handler(reply);
        reply->deleteLater();
    });
}

void ApiClient::getCollection(const QString& slug)
{
    const QUrl url(QStringLiteral("https://creaturecards.de/api/collection/")
        + QString::fromLatin1(QUrl::toPercentEncoding(slug)));
    send(QNetworkAccessManager::GetOperation, url, QByteArray(), QString(), [this](QNetworkReply* reply) {
        if (reply->error() != QNetworkReply::NoError) {
            emit requestFailed(reply->errorString());
            return;
        }
        const QJsonDocument document = QJsonDocument::fromJson(reply->readAll());
        if (!document.isObject()) {
            emit requestFailed(QStringLiteral("Invalid collection response"));
            return;
        }
        emit collectionLoaded(document.object().toVariantMap());
    });
}

void ApiClient::getChallenge()
{
    const QUrl url(QStringLiteral("https://creaturecards.de/api/challenge"));
    send(QNetworkAccessManager::GetOperation, url, QByteArray(), QString(), [this](QNetworkReply* reply) {
        if (reply->error() != QNetworkReply::NoError) {
            emit requestFailed(reply->errorString());
            return;
        }
        const QJsonDocument document = QJsonDocument::fromJson(reply->readAll());
        if (!document.isObject()) {
            emit requestFailed(QStringLiteral("Invalid challenge response"));
            return;
        }
        emit challengeLoaded(document.object().toVariantMap());
    });
}

void ApiClient::newPlayer(const QString& altcha)
{
    QJsonObject body;
    body.insert(QStringLiteral("altcha"), altcha);
    const QUrl url(QStringLiteral("https://creaturecards.de/api/newPlayer"));
    send(QNetworkAccessManager::PostOperation, url, QJsonDocument(body).toJson(QJsonDocument::Compact),
        QString(), [this](QNetworkReply* reply) {
            if (reply->error() != QNetworkReply::NoError) {
                emit requestFailed(reply->errorString());
                return;
            }
            const QJsonDocument document = QJsonDocument::fromJson(reply->readAll());
            if (!document.isObject()) {
                emit requestFailed(QStringLiteral("Invalid registration response"));
                return;
            }
            emit playerRegistered(document.object().toVariantMap());
        });
}

void ApiClient::discover(const QString& playerId, const QString& key, const QString& creatureId,
    const QString& secret, const QString& uid, int readCount, qint64 scanTime)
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
    const QUrl url(QStringLiteral("https://creaturecards.de/api/player/")
        + QString::fromLatin1(QUrl::toPercentEncoding(playerId)) + QStringLiteral("/discover/")
        + QString::fromLatin1(QUrl::toPercentEncoding(creatureId)));
    send(QNetworkAccessManager::PostOperation, url, QJsonDocument(body).toJson(QJsonDocument::Compact),
        key, [this](QNetworkReply* reply) {
            const QJsonDocument document = QJsonDocument::fromJson(reply->readAll());
            QVariantMap result = document.isObject() ? document.object().toVariantMap() : QVariantMap();
            const int status = reply->attribute(QNetworkRequest::HttpStatusCodeAttribute).toInt();
            if (status == 409) {
                result.insert(QStringLiteral("alreadyCounted"), true);
                emit discoveryFinished(result);
                return;
            }
            if (reply->error() != QNetworkReply::NoError) {
                emit requestFailed(reply->errorString());
                return;
            }
            emit discoveryFinished(result);
        });
}
