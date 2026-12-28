.pragma library

var BASE64_CHARS = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

function decodeBase64(text) {
    var clean = String(text || "").replace(/[^A-Za-z0-9+/=]/g, "");
    var bytes = [];
    var buffer = 0;
    var bits = 0;
    for (var i = 0; i < clean.length; ++i) {
        var character = clean.charAt(i);
        if (character === "=") {
            break;
        }
        var value = BASE64_CHARS.indexOf(character);
        if (value < 0) {
            continue;
        }
        buffer = (buffer << 6) | value;
        bits += 6;
        if (bits >= 8) {
            bits -= 8;
            bytes.push((buffer >> bits) & 255);
            buffer &= (1 << bits) - 1;
        }
    }
    return bytes;
}

function paintSprite(context, options) {
    var pixelSize = options.pixelSize || 1;
    var palette = options.palette || [];
    var frame = options.frame || 0;
    var bytes = decodeBase64(options.spriteData);
    if (bytes.length >= 722) {
        for (var pixel = 0; pixel < 38 * 38; ++pixel) {
            var value = bytes[Math.floor(pixel / 2)];
            var colorIndex = pixel % 2 === 0 ? value >> 4 : value & 15;
            context.fillStyle = palette[colorIndex] || "#000000";
            context.fillRect(
                (frame + Math.floor(pixel / 38)) * pixelSize,
                (frame + (pixel % 38)) * pixelSize,
                pixelSize,
                pixelSize)
        }
    }
}

function paintCard(context, options) {
    var pixelSize = options.pixelSize || 1;
    var palette = options.palette || [];
    var traits = options.traits || [];
    var textColor = options.textColor || "#ffffff";
    context.clearRect(0, 0, 42 * pixelSize, 65 * pixelSize);
    paintSprite(context, {
        pixelSize: pixelSize,
        spriteData: options.spriteData,
        palette: palette,
        frame: 2
    });

    context.fillStyle = textColor;
    context.textBaseline = "middle";
    context.textAlign = "left";
    context.font = "bold " + (2.6 * pixelSize) + "px monospace";
    context.fillText(String(options.creatureName || ""), 2 * pixelSize, 43.2 * pixelSize, 38 * pixelSize);

    context.font = (1.75 * pixelSize) + "px monospace";
    var typeText = String(options.typeLabel || "Type") + ": " + String(options.typeName || "Default");
    context.fillText(typeText, 2 * pixelSize, 47 * pixelSize, 27 * pixelSize);
    if (options.cardId) {
        context.textAlign = "right";
        context.fillText(String(options.cardId), 40 * pixelSize, 47 * pixelSize, 18 * pixelSize);
        context.textAlign = "left";
    }

    var line = 0.12 * pixelSize;
    var lineMiddle = Math.floor(49 * pixelSize) + 0.5;
    context.fillRect(2 * pixelSize, lineMiddle - line / 2, 38 * pixelSize, line);
    var labels = ["I", "II", "III"];
    for (var trait = 0; trait < 3; ++trait) {
        var row = (52.6 + trait * 4) * pixelSize;
        context.font = (1.6 * pixelSize) + "px monospace";
        context.fillText(labels[trait], 2 * pixelSize, row);
        context.font = "bold " + (2.8 * pixelSize) + "px monospace";
        var traitValue = traits[trait];
        context.fillText(
            traitValue === undefined || traitValue === null ? "" : String(traitValue),
            5.6 * pixelSize,
            row,
            34 * pixelSize)
    }
}
