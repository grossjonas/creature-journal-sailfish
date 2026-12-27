import QtQuick 2.0
import Sailfish.Silica 1.0

Page {
    id: page
    allowedOrientations: Orientation.All
    property var player: playerService.player()
    property string statusText: ""

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        Column {
            id: column
            width: page.width
            spacing: Theme.paddingLarge

            PageHeader {
                title: qsTr("Player")
            }
            Label {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                text: player.player_id ? (player.username || player.player_id) : qsTr("Not registered")
                color: Theme.highlightColor
                font.pixelSize: Theme.fontSizeLarge
                wrapMode: Text.WordWrap
            }
            Label {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                text: player.player_id ? qsTr("ID: %1").arg(player.player_id) : ""
                visible: text.length > 0
                color: Theme.secondaryColor
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                text: player.player_id ? qsTr("Registered") : qsTr("Register")
                enabled: !player.player_id
                onClicked: playerService.registerPlayer()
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
        }
    }

    Connections {
        target: playerService
        onRegistrationFinished: function(player) {
            page.player = player
            page.statusText = qsTr("Player registered")
        }
        onRegistrationFailed: function(message) {
            page.statusText = message
        }
        onPlayerChanged: function(player) {
            page.player = player
        }
    }
}
