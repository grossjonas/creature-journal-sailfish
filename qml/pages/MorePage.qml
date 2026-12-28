import QtQuick 2.0
import Sailfish.Silica 1.0

Page {
    id: page
    allowedOrientations: Orientation.All
    property string statusText: ""
    property var events: []

    function updateEvents(entries) {
        events = entries || []
    }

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
                text: eventCache.fetching ? qsTr("Loading events ...") : qsTr("Load events")
                enabled: !eventCache.fetching
                onClicked: {
                    page.statusText = ""
                    eventCache.fetch()
                }
            }
            Repeater {
                model: page.events
                delegate: Label {
                    x: Theme.horizontalPageMargin
                    width: page.width - 2 * Theme.horizontalPageMargin
                    text: modelData.label || modelData.name || modelData.event_id || ""
                    visible: text.length > 0
                    color: modelData.is_fallback ? Theme.secondaryColor : Theme.primaryColor
                    wrapMode: Text.WordWrap
                }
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

    Component.onCompleted: page.updateEvents(eventCache.events())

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
        target: eventCache
        onEventsChanged: function(entries) {
            page.updateEvents(entries)
            page.statusText = qsTr("%1 events loaded").arg(entries.length)
        }
        onFetchStarted: {
            page.statusText = qsTr("Loading events ...")
        }
        onFetchFailed: function(message) {
            page.statusText = message
        }
    }
}
