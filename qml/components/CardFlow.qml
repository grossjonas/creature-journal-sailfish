import QtQuick 2.0
import Sailfish.Silica 1.0
import "CardGridLayout.js" as Layout

Flow {
    id: flow

    property var entries: []
    property int cardSize: 2
    property bool collectionMode: false
    property var ownCreatures: ({})
    property int availableWidth: parent.width
    property var grid: Layout.layout(availableWidth, cardSize)

    signal entryClicked(var entry)

    x: grid.left
    width: grid.gridWidth
    height: {
        var rows = Math.ceil(repeater.count / Math.max(1, grid.columns))
        return rows > 0 ? rows * grid.cardHeight + (rows - 1) * grid.gap : 0
    }
    spacing: grid.gap

    function typeName(entry) {
        return flow.collectionMode ? (entry.creature_type || "Default") : (entry.type || "Default")
    }

    function name(entry) {
        var fallback = flow.collectionMode ? entry.creature_id : entry.creature_id_hex
        return entry.name || fallback || ""
    }

    function traits(entry) {
        if (flow.collectionMode) {
            return entry.traits || []
        }
        return [entry.trait1 || "", entry.trait2 || "", entry.trait3 || ""]
    }

    function cardId(entry) {
        if (flow.collectionMode) {
            return entry.event_id ? entry.event_id + "-" + entry.creature_id : ""
        }
        return entry.verified
            ? (entry.event_id_hex || "") + "-" + entry.creature_id_hex
            : ""
    }

    function blurred(entry) {
        return flow.collectionMode && flow.ownCreatures[entry.creature_id] === undefined
    }

    Repeater {
        id: repeater
        model: flow.entries
        delegate: BackgroundItem {
            width: flow.grid.cardWidth
            height: flow.grid.cardHeight

            CreatureCard {
                anchors.centerIn: parent
                pixelSize: flow.grid.pixelSize
                spriteData: modelData.sprite_data || ""
                typeName: flow.typeName(modelData)
                typeIcon: modelData.type_icon || "file-neutral"
                creatureName: flow.name(modelData)
                traits: flow.traits(modelData)
                cardId: flow.cardId(modelData)
                typeColor: modelData.type_color || "#d86830"
                textColor: modelData.text_color || "#ffffff"
                palette: modelData.palette || []
                blurred: flow.blurred(modelData)
            }
            Label {
                anchors.centerIn: parent
                visible: flow.blurred(modelData)
                text: "?"
                color: "#000000"
                font.bold: true
                font.pixelSize: Theme.fontSizeLarge
            }
            onClicked: flow.entryClicked(modelData)
        }
    }
}
