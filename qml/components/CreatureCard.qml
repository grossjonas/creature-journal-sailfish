import QtQuick 2.0
import "CreatureCard.js" as Renderer

Rectangle {
    id: card

    property string spriteData: ""
    property string typeName: "Default"
    property string typeIcon: "file-neutral"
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
    opacity: blurred ? 0.35 : 1.0

    Canvas {
        id: canvas
        anchors.fill: parent
        onPaint: {
            var context = getContext("2d")
            Renderer.paintCard(context, {
                pixelSize: card.pixelSize,
                spriteData: card.spriteData,
                typeName: card.typeName,
                typeIcon: card.typeIcon,
                typeLabel: card.typeLabel,
                creatureName: card.creatureName,
                traits: card.traits,
                cardId: card.cardId,
                textColor: card.textColor,
                palette: card.palette
            })
            if (card.blurred) {
                Renderer.applyWashedOut(context, canvas.width, canvas.height, card.pixelSize, true)
            }
        }
    }

    onSpriteDataChanged: canvas.requestPaint()
    onTypeNameChanged: canvas.requestPaint()
    onTypeIconChanged: canvas.requestPaint()
    onTypeLabelChanged: canvas.requestPaint()
    onCreatureNameChanged: canvas.requestPaint()
    onTraitsChanged: canvas.requestPaint()
    onCardIdChanged: canvas.requestPaint()
    onTextColorChanged: canvas.requestPaint()
    onPaletteChanged: canvas.requestPaint()
    onPixelSizeChanged: canvas.requestPaint()
    onBlurredChanged: canvas.requestPaint()
    onTypeColorChanged: canvas.requestPaint()
    Component.onCompleted: canvas.requestPaint()
}
