#ifndef PLAYERSERVICE_H
#define PLAYERSERVICE_H

#include <QObject>
#include <QVariantMap>

class ApiClient;
class JournalBridge;

class PlayerService : public QObject
{
    Q_OBJECT
public:
    PlayerService(JournalBridge* journal, ApiClient* api, QObject* parent = nullptr);

    Q_INVOKABLE void registerPlayer();
    Q_INVOKABLE QVariantMap player() const;

signals:
    void playerChanged(const QVariantMap& player);
    void registrationFinished(const QVariantMap& player);
    void registrationFailed(const QString& message);

private slots:
    void challengeFinished(const QVariantMap& challenge);
    void playerRegistered(const QVariantMap& reply);
    void apiRequestFailed(const QString& message);

private:
    QVariantMap publicPlayer(QVariantMap player) const;

    JournalBridge* m_journal;
    ApiClient* m_api;
    bool m_registering;
};

#endif
