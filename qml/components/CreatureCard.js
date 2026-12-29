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
                (frame + (pixel % 38)) * pixelSize,
                (frame + Math.floor(pixel / 38)) * pixelSize,
                pixelSize,
                pixelSize)
        }
    }
}

function iconLine(context, points, x, y, size, close) {
    context.beginPath();
    for (var i = 0; i < points.length; ++i) {
        var px = x + (points[i][0] - 0.5) * size;
        var py = y + (points[i][1] - 0.5) * size;
        if (i === 0) {
            context.moveTo(px, py);
        } else {
            context.lineTo(px, py);
        }
    }
    if (close && context.closePath) {
        context.closePath();
    }
    context.stroke();
}

function drawIcon(context, name, x, y, size, color) {
    if (!context.beginPath || !context.moveTo || !context.lineTo || !context.stroke
        || !context.save || !context.restore) {
        return;
    }
    context.save();
    context.strokeStyle = color;
    context.lineWidth = Math.max(1, size * 0.1);
    context.lineCap = "round";
    context.lineJoin = "round";
    if (name === "bolt") {
        iconLine(context, [[0.58, 0.04], [0.25, 0.55], [0.48, 0.55], [0.36, 0.96],
            [0.78, 0.4], [0.53, 0.4], [0.7, 0.04]], x, y, size, true);
    } else if (name === "sitemap") {
        iconLine(context, [[0.4, 0.05], [0.6, 0.05], [0.6, 0.25], [0.4, 0.25]], x, y, size, true);
        iconLine(context, [[0.1, 0.7], [0.3, 0.7], [0.3, 0.95], [0.1, 0.95]], x, y, size, true);
        iconLine(context, [[0.7, 0.7], [0.9, 0.7], [0.9, 0.95], [0.7, 0.95]], x, y, size, true);
        iconLine(context, [[0.5, 0.25], [0.5, 0.45], [0.2, 0.45], [0.2, 0.7]], x, y, size, false);
        iconLine(context, [[0.5, 0.45], [0.8, 0.45], [0.8, 0.7]], x, y, size, false);
    } else if (name === "leaf") {
        iconLine(context, [[0.15, 0.8], [0.2, 0.4], [0.45, 0.15], [0.85, 0.1],
            [0.8, 0.5], [0.55, 0.8], [0.15, 0.8]], x, y, size, true);
        iconLine(context, [[0.2, 0.85], [0.7, 0.25]], x, y, size, false);
        iconLine(context, [[0.35, 0.65], [0.65, 0.35]], x, y, size, false);
    } else if (name === "mountain") {
        iconLine(context, [[0.05, 0.9], [0.35, 0.35], [0.5, 0.6], [0.65, 0.2],
            [0.95, 0.9], [0.05, 0.9]], x, y, size, true);
        iconLine(context, [[0.25, 0.55], [0.35, 0.35], [0.45, 0.55]], x, y, size, false);
    } else if (name === "ghost") {
        iconLine(context, [[0.2, 0.9], [0.2, 0.4], [0.3, 0.15], [0.5, 0.05],
            [0.7, 0.15], [0.8, 0.4], [0.8, 0.9], [0.65, 0.75], [0.5, 0.9],
            [0.35, 0.75], [0.2, 0.9]], x, y, size, true);
        iconLine(context, [[0.36, 0.4], [0.43, 0.4]], x, y, size, false);
        iconLine(context, [[0.57, 0.4], [0.64, 0.4]], x, y, size, false);
    } else if (name === "moon") {
        iconLine(context, [[0.7, 0.08], [0.45, 0.15], [0.25, 0.35], [0.2, 0.6],
            [0.35, 0.85], [0.6, 0.95], [0.8, 0.85], [0.55, 0.75], [0.4, 0.55],
            [0.45, 0.3], [0.7, 0.08]], x, y, size, true);
    } else if (name === "sparkles") {
        iconLine(context, [[0.5, 0.04], [0.58, 0.35], [0.86, 0.5], [0.58, 0.6],
            [0.5, 0.96], [0.42, 0.6], [0.14, 0.5], [0.42, 0.35], [0.5, 0.04]], x, y, size, true);
        iconLine(context, [[0.18, 0.12], [0.22, 0.25], [0.35, 0.3], [0.22, 0.35],
            [0.18, 0.48], [0.14, 0.35], [0.01, 0.3], [0.14, 0.25], [0.18, 0.12]], x, y, size, true);
        iconLine(context, [[0.82, 0.12], [0.86, 0.25], [0.99, 0.3], [0.86, 0.35],
            [0.82, 0.48], [0.78, 0.35], [0.65, 0.3], [0.78, 0.25], [0.82, 0.12]], x, y, size, true);
    } else if (name === "sword") {
        iconLine(context, [[0.2, 0.8], [0.7, 0.2], [0.85, 0.1], [0.8, 0.3],
            [0.35, 0.85], [0.2, 0.8]], x, y, size, true);
        iconLine(context, [[0.15, 0.55], [0.45, 0.85]], x, y, size, false);
        iconLine(context, [[0.1, 0.9], [0.3, 0.7]], x, y, size, false);
    } else if (name === "shield") {
        iconLine(context, [[0.5, 0.05], [0.85, 0.2], [0.8, 0.6], [0.5, 0.95],
            [0.2, 0.6], [0.15, 0.2], [0.5, 0.05]], x, y, size, true);
        iconLine(context, [[0.5, 0.2], [0.5, 0.75]], x, y, size, false);
    } else {
        iconLine(context, [[0.25, 0.05], [0.65, 0.05], [0.85, 0.25], [0.85, 0.95],
            [0.25, 0.95], [0.25, 0.05]], x, y, size, true);
        iconLine(context, [[0.65, 0.05], [0.65, 0.25], [0.85, 0.25]], x, y, size, false);
        iconLine(context, [[0.38, 0.45], [0.72, 0.45]], x, y, size, false);
        iconLine(context, [[0.38, 0.62], [0.72, 0.62]], x, y, size, false);
        iconLine(context, [[0.38, 0.79], [0.62, 0.79]], x, y, size, false);
    }
    context.restore();
}

function blurPass(source, target, width, height, radius, horizontal) {
    var windowSize = radius * 2 + 1;
    var outer = horizontal ? height : width;
    var inner = horizontal ? width : height;
    for (var out = 0; out < outer; ++out) {
        var sums = [0, 0, 0, 0];
        for (var offset = -radius; offset <= radius; ++offset) {
            var initial = Math.max(0, Math.min(inner - 1, offset));
            var initialIndex = (horizontal ? out * width + initial : initial * width + out) * 4;
            for (var initialChannel = 0; initialChannel < 4; ++initialChannel) {
                sums[initialChannel] += source[initialIndex + initialChannel];
            }
        }
        for (var current = 0; current < inner; ++current) {
            var currentIndex = (horizontal ? out * width + current : current * width + out) * 4;
            for (var channel = 0; channel < 4; ++channel) {
                target[currentIndex + channel] = sums[channel] / windowSize;
            }
            var outgoing = Math.max(0, Math.min(inner - 1, current - radius));
            var incoming = Math.max(0, Math.min(inner - 1, current + radius + 1));
            var outgoingIndex = (horizontal ? out * width + outgoing : outgoing * width + out) * 4;
            var incomingIndex = (horizontal ? out * width + incoming : incoming * width + out) * 4;
            for (var updateChannel = 0; updateChannel < 4; ++updateChannel) {
                sums[updateChannel] += source[incomingIndex + updateChannel] - source[outgoingIndex + updateChannel];
            }
        }
    }
}

function blurredPixels(data, width, height, radius) {
    var source = new Uint8ClampedArray(data);
    var target = new Uint8ClampedArray(data.length);
    blurPass(source, target, width, height, radius, true);
    var swap = source;
    source = target;
    target = swap;
    blurPass(source, target, width, height, radius, false);
    return target;
}

function applyWashedOut(context, width, height, pixelSize, blur) {
    if (!context.getImageData || !context.putImageData || width <= 0 || height <= 0) {
        return;
    }
    try {
        var image = context.getImageData(0, 0, width, height);
        var data = image.data;
        if (blur) {
            var processed = blurredPixels(data, width, height, Math.max(1, Math.round(pixelSize || 1)));
            for (var copy = 0; copy < data.length; ++copy) {
                data[copy] = processed[copy];
            }
        }
        for (var i = 0; i < data.length; i += 4) {
            var gray = Math.round(0.2126 * data[i] + 0.7152 * data[i + 1] + 0.0722 * data[i + 2]);
            data[i] = gray;
            data[i + 1] = gray;
            data[i + 2] = gray;
        }
        context.putImageData(image, 0, 0);
    } catch (error) {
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
    var typeLabel = String(options.typeLabel || "Type") + ":";
    var typeX = 2 * pixelSize;
    context.fillText(typeLabel, typeX, 47 * pixelSize);
    var labelWidth = context.measureText ? context.measureText(typeLabel).width : typeLabel.length * 1.1 * pixelSize;
    typeX += labelWidth + pixelSize;
    drawIcon(context, options.typeIcon || "file-neutral", typeX + 0.95 * pixelSize,
        47 * pixelSize, 1.9 * pixelSize, textColor);
    typeX += 2.2 * pixelSize;
    var typeRoom = 40 * pixelSize - typeX - (options.cardId ? 18 * pixelSize : 0);
    context.fillText(String(options.typeName || "Default"), typeX, 47 * pixelSize, Math.max(1, typeRoom));
    if (options.cardId) {
        context.textAlign = "right";
        context.fillText(String(options.cardId), 40 * pixelSize, 47 * pixelSize, 18 * pixelSize);
        context.textAlign = "left";
    }

    var line = 0.12 * pixelSize;
    var lineMiddle = Math.floor(49 * pixelSize) + 0.5;
    context.fillRect(2 * pixelSize, lineMiddle - line / 2, 38 * pixelSize, line);
    var traitIcons = ["sword", "shield", "bolt"];
    for (var trait = 0; trait < 3; ++trait) {
        var row = (52.6 + trait * 4) * pixelSize;
        drawIcon(context, traitIcons[trait], 3.3 * pixelSize, row, 2.6 * pixelSize, textColor);
        context.font = (2.8 * pixelSize) + "px monospace";
        var traitValue = traits[trait];
        context.fillText(
            traitValue === undefined || traitValue === null ? "" : String(traitValue),
            5.6 * pixelSize,
            row,
            34 * pixelSize)
    }
}
