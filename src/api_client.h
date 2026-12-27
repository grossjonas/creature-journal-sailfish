#ifndef APICLIENT_H
#define APICLIENT_H

#include <QObject>
#include <QNetworkAccessManager>
#include <QNetworkReply>
#include <QString>
#include <QVariantMap>
#include <functional>

class ApiClient : public QObject
{
    Q_OBJECT
public:
    explicit ApiClient(QObject* parent = nullptr);

    Q_INVOKABLE void getCollection(const QString& slug);
    Q_INVOKABLE void discover(const QString& playerId, const QString& key, const QString& creatureId,
        const QString& secret, const QString& uid = QString(), int readCount = -1, qint64 scanTime = 0);

signals:
    void collectionLoaded(const QVariantMap& collection);
    void discoveryFinished(const QVariantMap& reply);
    void requestFailed(const QString& message);

private:
    void send(QNetworkAccessManager::Operation operation, const QUrl& url, const QByteArray& body,
        const QString& key, std::function<void(QNetworkReply*)> handler);

    QNetworkAccessManager* m_network;
};

#endif
