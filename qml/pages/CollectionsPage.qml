import QtQuick 2.0
import Sailfish.Silica 1.0
import "../components" as Components
import "../components/Navigation.js" as Navigation

Page {
    id: page
    allowedOrientations: Orientation.All
    property var collections: []
    property string statusText: ""

    function reload() {
        var refs = journalBridge.collections()
        var result = []
        for (var i = 0; i < refs.length; ++i) {
            if (journalBridge.inCollection(refs[i].slug).length > 0) {
                result.push(refs[i])
            }
        }
        collections = result
    }

    function selectTab(target) {
        var action = Navigation.showTab(pageStack, target, function(url) { return Qt.resolvedUrl(url) })
        if (action === "scan") {
            nfcScanner.scan()
        }
    }

    function info(reference) {
        var cached = collectionCache.get(reference.slug)
        var downloaded = cached.entries || []
        var entries = journalBridge.collectionCards(reference.slug, downloaded)
        var ownList = journalBridge.inCollection(reference.slug)
        var own = {}
        for (var i = 0; i < ownList.length; ++i) {
            own[ownList[i].creature_id_hex] = true
        }
        var found = 0
        for (var j = 0; j < entries.length; ++j) {
            if (own[entries[j].creature_id]) {
                found += 1
            }
        }
        var total = cached.entries !== undefined
            ? entries.length
            : Math.max(reference.amount || 0, ownList.length)
        var preview = null
        if (entries.length > 0) {
            preview = entries[0]
            if (cached.icon_id) {
                for (var k = 0; k < entries.length; ++k) {
                    if (String(entries[k].creature_id).toUpperCase() === String(cached.icon_id).toUpperCase()) {
                        preview = entries[k]
                        break
                    }
                }
            }
        } else if (ownList.length > 0) {
            preview = ownList[0]
        }
        return {
            found: found,
            total: total,
            complete: total > 0 && found === total
                && (cached.entries !== undefined || (reference.amount || 0) > 0),
            progress: total > 0 ? found / total : 0,
            preview: preview
        }
    }

    Component.onCompleted: reload()

    SilicaListView {
        id: list
        anchors.fill: parent
        anchors.bottomMargin: tabBar.height
        model: page.collections
        header: Column {
            width: list.width
            PageHeader {
                title: qsTr("Collections") + " (" + page.collections.length + ")"
            }
            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: page.statusText
                visible: text.length > 0
                color: Theme.secondaryHighlightColor
                wrapMode: Text.WordWrap
            }
            Label {
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: qsTr("No collections yet")
                visible: page.collections.length === 0
                color: Theme.secondaryColor
                wrapMode: Text.WordWrap
            }
        }
        delegate: BackgroundItem {
            id: delegate
            width: list.width
            height: row.height + Theme.paddingLarge * 2
            property var collectionInfo: page.info(modelData)

            Row {
                id: row
                x: Theme.horizontalPageMargin
                y: Theme.paddingLarge
                width: parent.width - 2 * Theme.horizontalPageMargin
                spacing: Theme.paddingLarge
                height: Math.max(column.height, preview.visible ? preview.height : 0)

                Components.SpritePreview {
                    id: preview
                    visible: collectionInfo.preview !== null
                    spriteData: collectionInfo.preview ? collectionInfo.preview.sprite_data : ""
                    palette: collectionInfo.preview ? collectionInfo.preview.palette : []
                    typeColor: collectionInfo.preview ? collectionInfo.preview.type_color : "#d86830"
                    blurred: !collectionInfo.complete
                    pixelSize: 1
                }
                Column {
                    id: column
                    width: parent.width - (preview.visible ? preview.width + parent.spacing : 0)
                    spacing: Theme.paddingSmall

                    Label {
                        text: modelData.name
                        color: delegate.highlighted ? Theme.highlightColor : Theme.primaryColor
                        font.pixelSize: Theme.fontSizeLarge
                        wrapMode: Text.WordWrap
                    }
                    Label {
                        text: collectionInfo.complete
                            ? qsTr("Complete: %1 cards").arg(collectionInfo.total)
                            : qsTr("%1 of %2 cards").arg(collectionInfo.found).arg(collectionInfo.total)
                        color: collectionInfo.complete ? Theme.primaryColor : Theme.secondaryColor
                        font.pixelSize: Theme.fontSizeSmall
                    }
                    Item {
                        width: parent.width
                        height: 6
                        visible: !collectionInfo.complete && collectionInfo.total > 0
                        Rectangle {
                            anchors.fill: parent
                            radius: 3
                            color: Theme.secondaryColor
                            Rectangle {
                                width: parent.width * collectionInfo.progress
                                height: parent.height
                                radius: 3
                                color: Theme.highlightColor
                            }
                        }
                    }
                }
            }
            onClicked: pageStack.push(Qt.resolvedUrl("CollectionDetailPage.qml"), { slug: modelData.slug })
        }
        VerticalScrollDecorator { }
        PullDownMenu {
            MenuItem {
                text: qsTr("Refresh collections")
                onClicked: {
                    for (var i = 0; i < page.collections.length; ++i) {
                        collectionCache.fetch(page.collections[i].slug)
                    }
                }
            }
            MenuItem {
                text: qsTr("Sync discoveries")
                onClicked: syncService.sync()
            }
        }
    }

    Components.AppTabBar {
        id: tabBar
        anchors.bottom: parent.bottom
        currentPage: "CollectionsPage.qml"
        onTabSelected: page.selectTab(target)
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
        target: collectionCache
        onCollectionChanged: page.reload()
        onFetchFailed: function(slug, message) {
            page.statusText = qsTranslate("Errors", message)
        }
    }
    Connections {
        target: syncService
        onSyncFinished: page.reload()
        onSyncFailed: function(message) {
            page.statusText = qsTranslate("Errors", message)
        }
    }
}
