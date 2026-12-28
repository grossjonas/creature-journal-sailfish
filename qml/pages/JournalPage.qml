import QtQuick 2.0
import Sailfish.Silica 1.0

Page {
    id: page
    allowedOrientations: Orientation.All
    property var creatures: journalBridge.list()

    function reload() {
        creatures = journalBridge.list()
    }

    SilicaListView {
        id: list
        anchors.fill: parent
        model: page.creatures
        header: PageHeader {
            title: qsTr("Creature Journal")
        }
        delegate: BackgroundItem {
            id: delegate
            width: list.width
            height: column.height + Theme.paddingLarge * 2

            Column {
                id: column
                x: Theme.horizontalPageMargin
                y: Theme.paddingLarge
                width: parent.width - 2 * Theme.horizontalPageMargin
                spacing: Theme.paddingSmall

                Label {
                    text: modelData.name + " (" + modelData.creature_id_hex + ")"
                    color: delegate.highlighted ? Theme.highlightColor : Theme.primaryColor
                    font.pixelSize: Theme.fontSizeLarge
                }
                Label {
                    text: modelData.type + " · " + modelData.secret
                    color: Theme.secondaryColor
                    font.pixelSize: Theme.fontSizeSmall
                    truncateMode: TruncateMode.Fade
                }
            }
            onClicked: pageStack.push(Qt.resolvedUrl("CreaturePage.qml"), { creature: modelData })
        }
        VerticalScrollDecorator { }
        PullDownMenu {
            MenuItem {
                text: qsTr("Scan card")
                onClicked: nfcScanner.scan()
            }
            MenuItem {
                text: qsTr("Collections")
                onClicked: pageStack.push(Qt.resolvedUrl("CollectionsPage.qml"))
            }
            MenuItem {
                text: qsTr("Sync discoveries")
                onClicked: syncService.sync()
            }
            MenuItem {
                text: qsTr("Player")
                onClicked: pageStack.push(Qt.resolvedUrl("PlayerPage.qml"))
            }
            MenuItem {
                text: qsTr("More")
                onClicked: pageStack.push(Qt.resolvedUrl("MorePage.qml"))
            }
        }
    }

    Label {
        id: status
        anchors.bottom: parent.bottom
        anchors.horizontalCenter: parent.horizontalCenter
        width: parent.width - 2 * Theme.horizontalPageMargin
        horizontalAlignment: Text.AlignHCenter
        color: Theme.secondaryHighlightColor
        visible: text.length > 0
        wrapMode: Text.WordWrap
    }

    Connections {
        target: nfcScanner
        onScanStarted: status.text = qsTr("Hold the card near the phone")
        onScanFinished: function(creature) {
            page.reload()
            status.text = ""
            pageStack.push(Qt.resolvedUrl("CreaturePage.qml"), { creature: creature })
        }
        onTeamCardScanned: function(creature) {
            status.text = qsTr("Joining team %1 ...").arg(creature.name || creature.creature_id_hex)
            playerService.joinTeam(creature)
        }
        onScanFailed: function(message) {
            status.text = message
        }
    }

    Connections {
        target: playerService
        onTeamJoined: function(card) {
            page.reload()
            status.text = qsTr("Team joined: %1").arg(card.name || card.creature_id_hex)
            pageStack.push(Qt.resolvedUrl("CreaturePage.qml"), { creature: card })
        }
        onPlayerError: function(message) {
            status.text = message
        }
        onRegistrationFailed: function(message) {
            status.text = message
        }
    }

    Connections {
        target: syncService
        onSyncFinished: function(reported, failed) {
            page.reload()
            status.text = qsTr("Sync: %1 reported, %2 failed").arg(reported).arg(failed)
        }
        onSyncFailed: function(message) {
            status.text = message
        }
    }
}
