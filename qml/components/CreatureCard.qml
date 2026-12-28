import QtQuick 2.0
import "CreatureCard.js" as Renderer

Rectangle {
    id: card

    property string spriteData: ""
    property string typeName: "Default"
    property string typeLabel: qsTr("Type")
    property string creatureName: ""
    property var traits: []
    property string cardId: ""
    property string typeColor: "#d86830"
    property string textColor: "#ffffff"
    property var palette: []
    property int pixelSize: 3
    property bool blurred: false

    width: 42 * pixelSize
    height: 65 * pixelSize
    radius: 1.2 * pixelSize
    color: typeColor
    opacity: blurred ? 0.45 : 1.0

    Canvas {
        id: canvas
        anchors.fill: parent
        onPaint: Renderer.paintCard(getContext("2d"), {
            pixelSize: card.pixelSize,
            spriteData: card.spriteData,
            typeName: card.typeName,
            typeLabel: card.typeLabel,
            creatureName: card.creatureName,
            traits: card.traits,
            cardId: card.cardId,
            textColor: card.textColor,
            palette: card.palette
        })
    }

    onSpriteDataChanged: canvas.requestPaint()
    onTypeNameChanged: canvas.requestPaint()
    onTypeLabelChanged: canvas.requestPaint()
    onCreatureNameChanged: canvas.requestPaint()
    onTraitsChanged: canvas.requestPaint()
    onCardIdChanged: canvas.requestPaint()
    onTextColorChanged: canvas.requestPaint()
    onPaletteChanged: canvas.requestPaint()
    onPixelSizeChanged: canvas.requestPaint()
    Component.onCompleted: canvas.requestPaint()
}
