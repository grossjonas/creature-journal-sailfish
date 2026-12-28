import QtQuick 2.0
import Sailfish.Silica 1.0

Page {
    id: page
    allowedOrientations: Orientation.All
    property string statusText: ""
    property var events: ({})

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        Column {
            id: column
            width: page.width
            spacing: Theme.paddingLarge

            PageHeader {
                title: qsTr("More")
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                text: qsTr("Settings")
                onClicked: pageStack.push(Qt.resolvedUrl("SettingsPage.qml"))
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                text: qsTr("Sync discoveries")
                onClicked: {
                    page.statusText = ""
                    syncService.sync()
                }
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                text: qsTr("Load events")
                onClicked: {
                    page.statusText = ""
                    apiClient.getEvents()
                }
            }
            Label {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                text: page.events.fallback_event ? qsTr("Fallback event: %1").arg(page.events.fallback_event.event_id || page.events.fallback_event.name || "") : ""
                visible: text.length > 0
                color: Theme.secondaryColor
                wrapMode: Text.WordWrap
            }
            Label {
                id: status
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                horizontalAlignment: Text.AlignHCenter
                text: page.statusText
                visible: text.length > 0
                color: Theme.secondaryHighlightColor
                wrapMode: Text.WordWrap
            }
            Label {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                text: qsTr("Creature Cards: https://creaturecards.de")
                color: Theme.secondaryColor
                wrapMode: Text.WordWrap
            }
        }
    }

    Connections {
        target: syncService
        onSyncFinished: function(reported, failed) {
            page.statusText = qsTr("Sync: %1 reported, %2 failed").arg(reported).arg(failed)
        }
        onSyncFailed: function(message) {
            page.statusText = message
        }
    }

    Connections {
        target: apiClient
        onEventsLoaded: function(events) {
            page.events = events
            page.statusText = qsTr("%1 events loaded").arg((events.events || []).length)
        }
        onRequestFailedFor: function(operation, message, status, playerId, creatureId) {
            if (operation === "getEvents") {
                page.statusText = message
            }
        }
    }
}
