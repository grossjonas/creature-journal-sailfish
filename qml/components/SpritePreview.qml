import QtQuick 2.0
import "CreatureCard.js" as Renderer

Rectangle {
    id: preview

    property string spriteData: ""
    property var palette: []
    property color typeColor: "#d86830"
    property bool blurred: false
    property int pixelSize: 1

    width: 38 * pixelSize
    height: 38 * pixelSize
    radius: 2 * pixelSize
    color: typeColor
    opacity: blurred ? 0.45 : 1.0

    Canvas {
        id: canvas
        anchors.fill: parent
        onPaint: {
            var context = getContext("2d")
            context.clearRect(0, 0, preview.width, preview.height)
            Renderer.paintSprite(context, {
                pixelSize: preview.pixelSize,
                spriteData: preview.spriteData,
                palette: preview.palette
            })
        }
    }

    onSpriteDataChanged: canvas.requestPaint()
    onPaletteChanged: canvas.requestPaint()
    onPixelSizeChanged: canvas.requestPaint()
    Component.onCompleted: canvas.requestPaint()
}
