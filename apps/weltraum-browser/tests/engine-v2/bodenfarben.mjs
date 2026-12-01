export async function decodePhoto(png) {
  const image = new Image();
  image.src = `data:image/png;base64,${png}`;
  await image.decode();
  const canvas = new OffscreenCanvas(image.naturalWidth, image.naturalHeight);
  const context = canvas.getContext("2d", { willReadFrequently: true });
  context.drawImage(image, 0, 0);
  return context.getImageData(0, 0, canvas.width, canvas.height);
}

export function referenceLandMask(photo) {
  // Traced dry shorelines and island silhouettes of the 1672 × 941 target image.
  const landContours = [
    [[0, 508], [15, 468], [105, 469], [137, 511], [223, 515], [283, 550], [359, 548],
      [412, 566], [432, 610], [489, 613], [547, 646], [618, 660], [678, 682],
      [795, 700], [877, 710], [967, 752], [1050, 795], [1127, 867], [1139, 941], [0, 941]],
    [[0, 331], [45, 326], [110, 340], [112, 374], [158, 353], [148, 336], [181, 331],
      [248, 354], [252, 379], [272, 395], [274, 427], [284, 447], [197, 465], [0, 466]],
    [[269, 389], [299, 369], [315, 345], [338, 338], [350, 367], [378, 363], [408, 299],
      [430, 250], [448, 263], [470, 331], [493, 281], [515, 355], [538, 386], [467, 395]],
    [[404, 484], [447, 463], [479, 431], [516, 403], [513, 359], [537, 345], [546, 314],
      [579, 310], [581, 332], [639, 331], [644, 354], [665, 370], [665, 333], [702, 317],
      [766, 310], [833, 324], [843, 353], [824, 370], [883, 383], [903, 404], [911, 431],
      [946, 444], [1000, 458], [1006, 480], [1037, 496], [931, 502], [800, 516], [644, 515], [519, 502]],
    [[814, 386], [841, 325], [864, 310], [896, 280], [925, 270], [939, 304], [966, 316],
      [989, 299], [1027, 286], [1063, 300], [1107, 299], [1130, 326], [1154, 377], [1129, 387], [1002, 394]],
    [[986, 447], [1046, 415], [1063, 387], [1117, 369], [1154, 341], [1171, 293], [1128, 278],
      [1137, 253], [1194, 236], [1284, 241], [1296, 263], [1255, 283], [1237, 322], [1266, 368],
      [1306, 339], [1348, 297], [1377, 246], [1380, 199], [1328, 170], [1267, 160], [1267, 134],
      [1345, 84], [1434, 59], [1523, 45], [1579, 66], [1614, 48], [1667, 55], [1672, 141],
      [1672, 615], [1532, 598], [1385, 580], [1207, 572], [1120, 527], [1043, 481]],
  ];
  // The blue-lit tree crowns, stems and deep foliage are marked spatially.
  const plantContours = [
    [[0, 331], [42, 326], [110, 340], [103, 351], [72, 357], [63, 381], [88, 389], [82, 404], [0, 408]],
    [[69, 404], [117, 372], [152, 369], [163, 351], [147, 337], [181, 331], [195, 344],
      [249, 356], [250, 367], [224, 371], [224, 382], [270, 397], [259, 421], [223, 433], [129, 440]],
    [[506, 368], [524, 345], [546, 341], [550, 329], [544, 318], [559, 310], [581, 314],
      [583, 328], [631, 329], [646, 344], [638, 355], [616, 352], [625, 375], [658, 393], [649, 419],
      [608, 449], [566, 443], [531, 459], [499, 467], [485, 450], [518, 428], [541, 401], [547, 379]],
    [[652, 462], [680, 429], [673, 387], [685, 369], [670, 357], [669, 333], [702, 317],
      [771, 312], [832, 325], [840, 348], [821, 358], [824, 379], [880, 382], [899, 406],
      [875, 440], [903, 462], [868, 471], [794, 478], [715, 470]],
    [[940, 469], [944, 454], [965, 448], [994, 458], [1000, 472], [982, 482]],
    [[1033, 439], [1051, 415], [1068, 382], [1117, 371], [1154, 338], [1172, 294], [1128, 278],
      [1137, 254], [1194, 236], [1283, 242], [1292, 264], [1255, 283], [1237, 318], [1266, 355],
      [1253, 382], [1203, 386], [1157, 417], [1108, 421], [1092, 441]],
    [[1267, 134], [1345, 84], [1434, 59], [1524, 45], [1579, 66], [1614, 48], [1667, 55],
      [1672, 86], [1630, 94], [1615, 143], [1672, 140], [1672, 343], [1617, 369], [1552, 359],
      [1516, 326], [1472, 352], [1430, 321], [1384, 314], [1347, 326], [1338, 312], [1375, 256],
      [1410, 239], [1414, 205], [1370, 165], [1326, 168], [1270, 157]],
    [[1390, 400], [1421, 385], [1447, 344], [1494, 313], [1568, 327], [1629, 352], [1672, 350],
      [1672, 523], [1622, 519], [1589, 480], [1538, 483], [1501, 474], [1448, 482], [1406, 459]],
    [[1263, 371], [1288, 355], [1327, 356], [1380, 350], [1424, 369], [1401, 401], [1304, 409], [1255, 395]],
    [[0, 515], [15, 468], [105, 469], [136, 512], [213, 519], [265, 541], [284, 588],
      [262, 633], [215, 673], [171, 731], [104, 765], [47, 756], [0, 776]],
    [[129, 817], [171, 765], [215, 742], [247, 660], [278, 688], [324, 640], [348, 666],
      [379, 707], [373, 757], [393, 786], [359, 817], [343, 881], [284, 891], [222, 868], [165, 865]],
    [[465, 712], [489, 681], [518, 689], [542, 670], [564, 690], [591, 703], [588, 723],
      [561, 744], [522, 756], [493, 749]],
    [[568, 851], [584, 820], [608, 802], [635, 820], [643, 844], [623, 864], [593, 878]],
    [[710, 701], [737, 680], [763, 695], [792, 706], [786, 727], [758, 747], [724, 732]],
  ];
  const { width, height, data } = photo;
  const canvas = new OffscreenCanvas(width, height);
  const context = canvas.getContext("2d", { willReadFrequently: true });
  context.scale(width / 1672, height / 941);
  function rasterize(contours) {
    context.clearRect(0, 0, 1672, 941);
    for (const [first, ...points] of contours) {
      context.beginPath();
      context.moveTo(...first);
      for (const point of points) context.lineTo(...point);
      context.closePath();
      context.fill();
    }
    return context.getImageData(0, 0, width, height).data;
  }
  const raster = rasterize(landContours);
  const foliage = rasterize(plantContours);
  const land = new Uint8Array(width * height);
  for (let i = 0; i < land.length; i++) {
    const offset = i * 4;
    if (raster[offset + 3] < 128) continue;
    const r = data[offset], g = data[offset + 1], b = data[offset + 2];
    if (b > 185 && b - g > 38 && b - r > 72) continue;
    // Chroma identifies green, turquoise, purple and orange vegetation within the traced land.
    const green = g - r > Math.max(8, g * .09) && g >= b * .91;
    const violet = r - g > 5 && b - g > 8 && r > b * .72;
    const orange = r - g > 32 && g - b > 24 && b < r * .49;
    land[i] = foliage[offset + 3] >= 128 || green || violet || orange ? 2 : 1;
  }
  return land;
}

export async function groundColors(photo, land) {
  const { width, height, data } = photo;
  if (width * height !== land.length) throw Error(`Landmaske passt nicht zum Farbbild ${width} × ${height}.`);
  const levels = Array.from({ length: 256 }, () => [0, 0, 0, 0]);
  const maskPixels = new ImageData(width, height);
  let soilPixels = 0, plantPixels = 0;
  for (let i = 0; i < land.length; i++) {
    const offset = i * 4;
    maskPixels.data[offset + 3] = 255;
    if (land[i] === 0) continue;
    if (land[i] === 2) {
      plantPixels++;
      maskPixels.data[offset + 1] = 200;
      continue;
    }
    soilPixels++;
    maskPixels.data[offset] = 235;
    maskPixels.data[offset + 1] = 140;
    const r = data[offset], g = data[offset + 1], b = data[offset + 2];
    const level = Math.round(.2126 * r + .7152 * g + .0722 * b);
    const bucket = levels[level];
    bucket[0]++;
    bucket[1] += r;
    bucket[2] += g;
    bucket[3] += b;
  }
  if (soilPixels < 3 || plantPixels === 0) throw Error("Landmaske enthält keine auswertbaren Pflanzen und Bodenflächen.");
  function meanThird(sorted) {
    let remaining = soilPixels / 3;
    const sums = [0, 0, 0];
    for (const [count, r, g, b] of sorted) {
      if (count === 0) continue;
      const take = Math.min(count, remaining);
      sums[0] += r * take / count;
      sums[1] += g * take / count;
      sums[2] += b * take / count;
      remaining -= take;
      if (remaining === 0) break;
    }
    return sums.map(sum => Math.round(sum * 3 / soilPixels));
  }
  const darkest = meanThird(levels);
  const brightest = meanThird(levels.toReversed());
  const groundTexture = groundLuminanceDifference(photo, land);
  const canvas = new OffscreenCanvas(width, height);
  canvas.getContext("2d").putImageData(maskPixels, 0, 0);
  const blob = await canvas.convertToBlob();
  const maskPng = new Uint8Array(await blob.arrayBuffer()).toBase64();
  return { width, height, soilPixels, plantPixels, plantShare: plantPixels / (soilPixels + plantPixels), darkest, brightest, groundTexture, maskPng };
}

export function groundLuminanceDifference(photo, land) {
  const { width, height, data } = photo;
  if (width * height !== land.length) throw Error(`Landmaske passt nicht zum Farbbild ${width} × ${height}.`);
  const scaledWidth = 960;
  const scaledHeight = Math.max(1, Math.round(height * scaledWidth / width));
  const scaleX = width / scaledWidth, scaleY = height / scaledHeight;
  const luminance = new Float32Array(scaledWidth * scaledHeight);
  const nearest = new Float32Array(luminance.length);
  const ground = new Uint8Array(luminance.length);
  for (let y = 0; y < scaledHeight; y++) {
    const sourceY = (y + .5) * scaleY - .5;
    const y0 = Math.max(0, Math.floor(sourceY)), y1 = Math.min(height - 1, y0 + 1);
    const fy = Math.max(0, sourceY - y0);
    for (let x = 0; x < scaledWidth; x++) {
      const sourceX = (x + .5) * scaleX - .5;
      const x0 = Math.max(0, Math.floor(sourceX)), x1 = Math.min(width - 1, x0 + 1);
      const fx = Math.max(0, sourceX - x0);
      const a = y0 * width + x0, b = y0 * width + x1, c = y1 * width + x0, d = y1 * width + x1;
      const i = y * scaledWidth + x;
      const nearestX = Math.max(0, Math.min(width - 1, Math.round(sourceX)));
      const nearestY = Math.max(0, Math.min(height - 1, Math.round(sourceY)));
      ground[i] = land[nearestY * width + nearestX] === 1;
      const offset = (nearestY * width + nearestX) * 4;
      nearest[i] = (.2126 * data[offset] + .7152 * data[offset + 1] + .0722 * data[offset + 2]) / 255;
      const channel = offset => {
        const top = data[a * 4 + offset] * (1 - fx) + data[b * 4 + offset] * fx;
        const bottom = data[c * 4 + offset] * (1 - fx) + data[d * 4 + offset] * fx;
        return (top * (1 - fy) + bottom * fy) / 255;
      };
      luminance[i] = .2126 * channel(0) + .7152 * channel(1) + .0722 * channel(2);
    }
  }
  let horizontal = 0, vertical = 0, nearestHorizontal = 0, nearestVertical = 0, origins = 0;
  for (let y = 0; y + 1 < scaledHeight; y++) {
    for (let x = 0; x + 1 < scaledWidth; x++) {
      const i = y * scaledWidth + x;
      if (!ground[i] || !ground[i + 1] || !ground[i + scaledWidth]) continue;
      horizontal += Math.abs(luminance[i] - luminance[i + 1]);
      vertical += Math.abs(luminance[i] - luminance[i + scaledWidth]);
      nearestHorizontal += Math.abs(nearest[i] - nearest[i + 1]);
      nearestVertical += Math.abs(nearest[i] - nearest[i + scaledWidth]);
      origins++;
    }
  }
  return { width: scaledWidth, height: scaledHeight, origins, interpolation: "bilinear",
    horizontal: origins ? horizontal / origins : null, vertical: origins ? vertical / origins : null,
    meanAbsoluteDifferenceSum: origins ? (horizontal + vertical) / origins : null,
    nearest: { horizontal: origins ? nearestHorizontal / origins : null, vertical: origins ? nearestVertical / origins : null,
      meanAbsoluteDifferenceSum: origins ? (nearestHorizontal + nearestVertical) / origins : null } };
}

export function snapshotTerrain(projection, blocks) {
  for (const block of projection.drain().remesh) {
    if (block.bits) {
      blocks.set(block.key, { mixed: block.bits.some(byte => byte !== 255), faces: projection.mesh(block).length / 6 });
    } else blocks.delete(block.key);
  }
  let mixedCoreBlocks = 0, terrainFaces = 0;
  for (const { mixed, faces } of blocks.values()) {
    if (mixed) mixedCoreBlocks++;
    terrainFaces += faces;
  }
  return { coreBlocks: blocks.size, mixedCoreBlocks, terrainFaces, terrainQuads: terrainFaces };
}
