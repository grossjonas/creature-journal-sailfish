import QtQuick 2.0
import Sailfish.Silica 1.0

Page {
    id: page
    allowedOrientations: Orientation.All
    property var player: playerService.player()
    property string statusText: ""

    function eventLabel(eventId) {
        if (!eventId) {
            return ""
        }
        var event = eventCache.get(eventId)
        if (!event) {
            return eventId
        }
        if (event.is_fallback) {
            return ""
        }
        return event.label || event.name || event.event_id
    }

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
            Label {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                text: player.event_id && eventLabel(player.event_id).length > 0 ? qsTr("Event: %1").arg(eventLabel(player.event_id)) : ""
                visible: text.length > 0
                color: Theme.secondaryColor
            }
            Label {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                text: player.team_name ? qsTr("Team: %1").arg(player.team_name) : ""
                visible: text.length > 0
                color: Theme.secondaryColor
            }
            Label {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                text: player.journal_id ? qsTr("Journal: %1%2").arg(player.journal_id).arg(player.journal_linked ? " ✓" : "") : ""
                visible: text.length > 0
                color: Theme.secondaryColor
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                text: player.player_id ? qsTr("Refresh profile") : qsTr("Register")
                onClicked: {
                    page.statusText = ""
                    if (player.player_id) {
                        playerService.refresh()
                    } else {
                        playerService.registerPlayer()
                    }
                }
            }
            TextField {
                id: username
                width: parent.width
                visible: player.player_id
                label: qsTr("Username")
                text: player.username || ""
                placeholderText: qsTr("Empty restores the generated name")
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                visible: player.player_id
                text: qsTr("Rename")
                onClicked: {
                    page.statusText = ""
                    playerService.rename(username.text.trim())
                }
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                visible: player.player_id && player.journal_id && !player.journal_linked
                text: qsTr("Link legacy journal")
                onClicked: {
                    page.statusText = ""
                    playerService.linkLegacyJournal()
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
        onPlayerInfoRefreshed: function(player) {
            page.player = player
            page.statusText = qsTr("Profile refreshed")
        }
        onUsernameChanged: function(username) {
            page.statusText = qsTr("Username: %1").arg(username)
        }
        onJournalLinkFinished: function(reply) {
            page.statusText = reply.nonfatal ? qsTr("Journal already linked") : qsTr("Journal linked")
        }
        onTeamJoined: function(card) {
            page.statusText = qsTr("Team joined: %1").arg(card.name || card.creature_id_hex)
        }
        onPlayerError: function(message) {
            page.statusText = message
        }
        onRefreshFailed: function(message) {
            page.statusText = message
        }
    }
}
