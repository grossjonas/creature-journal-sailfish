import QtQuick 2.0
import Sailfish.Silica 1.0
import "../components" as Components
import "../components/AlbumLogic.js" as AlbumLogic
import "../components/Navigation.js" as Navigation

Page {
    id: page
    allowedOrientations: Orientation.All
    property var player: playerService.player()
    property string statusText: ""
    property var creatures: []
    property var statistics: ({ total: 0, verified: 0, unverified: 0, favouriteCount: 0, typeAlbums: [], eventAlbums: [] })

    function reload() {
        creatures = journalBridge.list()
        statistics = AlbumLogic.buildStatistics(creatures, eventCache)
    }

    function selectTab(target) {
        var action = Navigation.showTab(pageStack, target, function(url) { return Qt.resolvedUrl(url) })
        if (action === "scan") {
            nfcScanner.scan()
        }
    }

    function openAlbum(album) {
        if (album.count <= 0) {
            return
        }
        var label = album.label || album.name || album.id
        var emptyText = album.emptyText
        if (!emptyText) {
            emptyText = album.kind === "event"
                ? qsTr("No creatures found for %1").arg(label)
                : qsTr("No creatures of type %1").arg(label)
        }
        pageStack.push(Qt.resolvedUrl("JournalPage.qml"), {
            albumKind: album.kind,
            albumValue: album.id,
            albumTitle: label,
            albumEmptyText: emptyText
        })
    }

    function openFavourites() {
        openAlbum({
            kind: "favourites",
            id: "favourites",
            label: qsTr("Favourites"),
            count: statistics.favouriteCount,
            emptyText: qsTr("No favourites yet")
        })
    }

    Component.onCompleted: reload()

    function eventLabel(eventId) {
        if (!eventId) {
            return ""
        }
        var event = eventCache.get(eventId)
        if (!event || !event.event_id) {
            return eventId
        }
        if (event.is_fallback) {
            return ""
        }
        return event.label || event.name || event.event_id
    }

    function registeredLabel() {
        if (!player.registered_at) {
            return ""
        }
        return qsTr("Playing since: %1").arg(Qt.formatDateTime(new Date(player.registered_at), "yyyy-MM-dd"))
    }

    function openTeamCard() {
        if (player.team_card && player.team_card.creature_id_hex) {
            pageStack.push(Qt.resolvedUrl("CreaturePage.qml"), { creature: player.team_card })
        }
    }

    SilicaFlickable {
        anchors.fill: parent
        anchors.bottomMargin: tabBar.height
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
            BackgroundItem {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                height: Theme.itemSizeSmall
                visible: player.team_name ? true : false
                enabled: player.team_card && player.team_card.creature_id_hex
                onClicked: page.openTeamCard()
                Label {
                    anchors.fill: parent
                    anchors.leftMargin: Theme.paddingLarge
                    anchors.rightMargin: Theme.paddingLarge
                    text: player.team_name ? qsTr("Team: %1").arg(player.team_name) : ""
                    color: Theme.secondaryColor
                    verticalAlignment: Text.AlignVCenter
                    wrapMode: Text.WordWrap
                }
            }
            Label {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                text: registeredLabel()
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
                onTextChanged: {
                    if (text.length > 32) {
                        text = text.substring(0, 32)
                    }
                }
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
            SectionHeader {
                text: qsTr("Statistics")
            }
            Label {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                text: qsTr("Creatures discovered: %1").arg(statistics.total)
                color: Theme.primaryColor
                wrapMode: Text.WordWrap
            }
            Label {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                text: qsTr("Verified: %1").arg(statistics.verified)
                color: Theme.secondaryColor
            }
            Label {
                x: Theme.horizontalPageMargin
                width: page.width - 2 * Theme.horizontalPageMargin
                text: qsTr("Unverified: %1").arg(statistics.unverified)
                color: Theme.secondaryColor
            }
            SectionHeader {
                text: qsTr("Albums")
            }
            Components.AlbumRow {
                albumLabel: qsTr("Favourites")
                albumCount: statistics.favouriteCount
                albumColor: "#ff5470"
                albumEnabled: statistics.favouriteCount > 0
                onClicked: page.openFavourites()
            }
            SectionHeader {
                text: qsTr("Events")
                visible: page.statistics.eventAlbums.length > 0
            }
            Repeater {
                model: page.statistics.eventAlbums
                delegate: Components.AlbumRow {
                    albumLabel: modelData.label
                    albumCount: modelData.count
                    albumColor: Theme.highlightColor
                    albumEnabled: modelData.count > 0
                    onClicked: page.openAlbum(modelData)
                }
            }
            SectionHeader {
                text: qsTr("Types")
                visible: page.statistics.typeAlbums.length > 0
            }
            Repeater {
                model: page.statistics.typeAlbums
                delegate: Components.AlbumRow {
                    albumLabel: modelData.name
                    albumCount: modelData.count
                    albumColor: modelData.color
                    albumEnabled: modelData.count > 0
                    onClicked: page.openAlbum(modelData)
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

    Components.AppTabBar {
        id: tabBar
        anchors.bottom: parent.bottom
        currentPage: "PlayerPage.qml"
        onTabSelected: page.selectTab(target)
    }

    Connections {
        target: playerService
        onRegistrationFinished: function(player) {
            page.player = player
            page.statusText = qsTr("Player registered")
        }
        onRegistrationFailed: function(message) {
            page.statusText = qsTranslate("Errors", message)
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
            page.statusText = qsTranslate("Errors", message)
        }
        onRefreshFailed: function(message) {
            page.statusText = qsTranslate("Errors", message)
        }
    }

    Connections {
        target: syncService
        onCreatureChanged: page.reload()
        onSyncFinished: function(reported, failed) {
            page.reload()
        }
    }
    Connections {
        target: journalBridge
        onJournalChanged: page.reload()
    }
    Connections {
        target: eventCache
        onEventsChanged: page.reload()
    }
}
