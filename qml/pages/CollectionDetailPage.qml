import QtQuick 2.0
import Sailfish.Silica 1.0
import "../components" as Components

Page {
    id: page
    allowedOrientations: Orientation.All
    property string slug: ""
    property var collectionRef: ({})
    property var cached: ({})
    property var entries: []
    property var own: ({})
    property string sortCriteria: "collection"
    property string statusText: ""
    property bool downloading: false

    function reload() {
        var refs = journalBridge.collections()
        collectionRef = ({})
        for (var i = 0; i < refs.length; ++i) {
            if (refs[i].slug.toLowerCase() === slug.toLowerCase()) {
                collectionRef = refs[i]
                break
            }
        }
        cached = collectionCache.get(slug)
        var downloaded = cached.entries || []
        entries = journalBridge.collectionCards(slug, downloaded)
        var ownList = journalBridge.inCollection(slug)
        own = {}
        for (var j = 0; j < ownList.length; ++j) {
            own[ownList[j].creature_id_hex] = ownList[j]
        }
        entries = sortEntries(entries)
    }

    function timeFor(entry) {
        var creature = own[entry.creature_id]
        if (!creature || !creature.found) {
            return 0
        }
        var latest = 0
        for (var i = 0; i < creature.found.length; ++i) {
            latest = Math.max(latest, creature.found[i].timestamp || 0)
        }
        return latest
    }

    function sortEntries(list) {
        if (sortCriteria === "collection") {
            return list
        }
        var copy = list.slice()
        copy.sort(function(a, b) {
            var result = 0
            if (sortCriteria === "newest") {
                result = timeFor(b) - timeFor(a)
            } else if (sortCriteria === "oldest") {
                result = timeFor(a) - timeFor(b)
            } else if (sortCriteria === "name") {
                var aName = (a.name || "").toLowerCase()
                var bName = (b.name || "").toLowerCase()
                result = aName < bName ? -1 : (aName > bName ? 1 : 0)
            } else if (sortCriteria === "type") {
                var aType = a.creature_type || ""
                var bType = b.creature_type || ""
                result = aType < bType ? -1 : (aType > bType ? 1 : 0)
            } else if (sortCriteria === "event") {
                var aEvent = a.event_id || ""
                var bEvent = b.event_id || ""
                result = aEvent < bEvent ? -1 : (aEvent > bEvent ? 1 : 0)
            } else {
                result = (a.creature_id || "") < (b.creature_id || "") ? -1 : ((a.creature_id || "") > (b.creature_id || "") ? 1 : 0)
            }
            if (result !== 0) {
                return result
            }
            var aId = a.creature_id || ""
            var bId = b.creature_id || ""
            return aId < bId ? -1 : (aId > bId ? 1 : 0)
        })
        return copy
    }

    function isFound(entry) {
        return own[entry.creature_id] !== undefined
    }

    function openEntry(entry) {
        if (!isFound(entry)) {
            statusText = qsTr("Not discovered yet")
            return
        }
        pageStack.push(Qt.resolvedUrl("CreaturePage.qml"), { creature: own[entry.creature_id] })
    }

    function download() {
        if (!downloading) {
            statusText = ""
            collectionCache.fetch(slug)
        }
    }

    function sortIndex() {
        var criteria = ["collection", "newest", "oldest", "name", "type", "id", "event"]
        return Math.max(0, criteria.indexOf(sortCriteria))
    }

    Component.onCompleted: {
        reload()
        if (collectionCache.get(slug).entries === undefined) {
            download()
        }
    }

    SilicaListView {
        id: list
        anchors.fill: parent
        model: page.entries
        header: Column {
            width: list.width
            spacing: Theme.paddingLarge

            PageHeader {
                title: page.collectionRef.name || page.slug
            }
            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: page.cached.description || ""
                visible: text.length > 0
                color: Theme.secondaryColor
                wrapMode: Text.WordWrap
            }
            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: page.cached.artist ? qsTr("By %1").arg(page.cached.artist) : ""
                visible: text.length > 0
                color: Theme.secondaryColor
                wrapMode: Text.WordWrap
            }
            Button {
                anchors.horizontalCenter: parent.horizontalCenter
                text: qsTr("Update collection")
                enabled: !page.downloading
                onClicked: page.download()
            }
            ComboBox {
                width: parent.width
                label: qsTr("Sort")
                currentIndex: page.sortIndex()
                menu: ContextMenu {
                    MenuItem { text: qsTr("Collection order"); onClicked: { page.sortCriteria = "collection"; page.reload() } }
                    MenuItem { text: qsTr("Newest first"); onClicked: { page.sortCriteria = "newest"; page.reload() } }
                    MenuItem { text: qsTr("Oldest first"); onClicked: { page.sortCriteria = "oldest"; page.reload() } }
                    MenuItem { text: qsTr("Name"); onClicked: { page.sortCriteria = "name"; page.reload() } }
                    MenuItem { text: qsTr("Type"); onClicked: { page.sortCriteria = "type"; page.reload() } }
                    MenuItem { text: qsTr("ID"); onClicked: { page.sortCriteria = "id"; page.reload() } }
                    MenuItem { text: qsTr("Event"); onClicked: { page.sortCriteria = "event"; page.reload() } }
                }
            }
            BusyIndicator {
                anchors.horizontalCenter: parent.horizontalCenter
                running: page.downloading
                visible: page.downloading
                size: BusyIndicatorSize.Medium
            }
            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: page.statusText
                visible: text.length > 0
                color: Theme.secondaryHighlightColor
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.WordWrap
            }
            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: qsTr("No cards in this collection")
                visible: page.entries.length === 0 && !page.downloading
                color: Theme.secondaryColor
                wrapMode: Text.WordWrap
            }
        }
        delegate: BackgroundItem {
            width: list.width
            height: card.height + statusLabel.height + Theme.paddingLarge * 3

            Components.CreatureCard {
                id: card
                anchors.horizontalCenter: parent.horizontalCenter
                anchors.top: parent.top
                anchors.topMargin: Theme.paddingLarge
                pixelSize: 3
                spriteData: modelData.sprite_data || ""
                typeName: modelData.creature_type || "Default"
                creatureName: modelData.name || modelData.creature_id
                traits: modelData.traits || []
                cardId: modelData.event_id
                    ? modelData.event_id + "-" + modelData.creature_id
                    : ""
                typeColor: modelData.type_color || "#d86830"
                textColor: modelData.text_color || "#ffffff"
                palette: modelData.palette || []
                blurred: !page.isFound(modelData)
            }
            Label {
                id: statusLabel
                anchors.top: card.bottom
                anchors.topMargin: Theme.paddingSmall
                anchors.horizontalCenter: parent.horizontalCenter
                text: page.isFound(modelData) ? qsTr("Found") : qsTr("Not discovered yet")
                color: Theme.secondaryColor
                font.pixelSize: Theme.fontSizeSmall
            }
            onClicked: page.openEntry(modelData)
        }
        VerticalScrollDecorator { }
    }

    Connections {
        target: collectionCache
        onFetchStarted: function(slug) {
            if (slug.toLowerCase() === page.slug.toLowerCase()) {
                page.downloading = true
            }
        }
        onFetchFinished: function(slug, collection) {
            if (slug.toLowerCase() === page.slug.toLowerCase()) {
                page.downloading = false
                page.statusText = qsTr("Collection updated")
                page.reload()
            }
        }
        onFetchFailed: function(slug, message) {
            if (slug.toLowerCase() === page.slug.toLowerCase()) {
                page.downloading = false
                page.statusText = message
            }
        }
        onCollectionChanged: function(slug, collection) {
            if (slug.toLowerCase() === page.slug.toLowerCase()) {
                page.reload()
            }
        }
    }
    Connections {
        target: journalBridge
        onJournalChanged: page.reload()
    }
    Connections {
        target: playerService
        onCollectionsChanged: page.reload()
    }
    Connections {
        target: syncService
        onSyncFinished: page.reload()
    }
}
