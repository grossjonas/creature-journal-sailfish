import QtQuick 2.0
import Sailfish.Silica 1.0

Button {
    id: button

    property var settings: journalBridge.settings()
    property int cardSize: settings.card_size || 2

    text: qsTr("Card columns: %1").arg(cardSize)
    onClicked: {
        var next = cardSize >= 4 ? 2 : cardSize + 1
        var fields = {}
        fields.card_size = next
        var response = journalBridge.updateSettings(fields)
        if (response.ok) {
            settings = response.result
        }
    }

    Connections {
        target: journalBridge
        onSettingsChanged: function(settings) {
            button.settings = settings
        }
    }
}
