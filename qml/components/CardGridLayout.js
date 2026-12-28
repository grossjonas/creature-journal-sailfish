.pragma library

function layout(width, cardSize) {
    var screen = Math.max(46, Number(width) || 46)
    var size = Math.floor(Number(cardSize) || 2)
    if (size < 2) {
        size = 2
    }
    if (size > 4) {
        size = 4
    }
    var maxCardWidth = size === 2 ? 200 : (size === 3 ? 160 : 110)
    var edge = 8
    var wantedGap = 4
    var least = 2
    var columns = Math.max(1, Math.ceil((screen - 2 * edge) / (maxCardWidth + wantedGap)))
    while (columns > 1 && screen - (columns + 1) * least < 42 * columns) {
        columns -= 1
    }
    var pixelSize = Math.max(1, Math.floor((screen - (columns + 1) * least) / (42 * columns)))
    var free = screen - 42 * pixelSize * columns
    var gap = columns === 1 ? 0 : Math.min(wantedGap, Math.floor((free - 2 * least) / (columns - 1)))
    gap = Math.max(0, gap)
    var margin = Math.max(0, free - gap * (columns - 1))
    var gridWidth = 42 * pixelSize * columns + gap * (columns - 1)
    return {
        columns: columns,
        pixelSize: pixelSize,
        gap: gap,
        margin: margin,
        left: Math.floor(margin / 2),
        gridWidth: gridWidth,
        cardWidth: 42 * pixelSize,
        cardHeight: 65 * pixelSize
    }
}
