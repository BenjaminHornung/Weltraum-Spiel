use super::{Block, Cell, Terrain, Voxel, WIDTH};
use crate::sprengplatz::SIZE_CELLS;

impl Terrain {
    pub(crate) fn lagoon(data: &[u8]) -> Result<Self, &'static str> {
        let [width, ceiling, depth] = SIZE_CELLS.map(|size| size as usize);
        if data.len() < width * depth {
            return Err("lagoon heightmap must contain 512 x 512 columns");
        }
        let (heights, extension) = data.split_at(width * depth);
        if heights.iter().any(|&height| usize::from(height) > ceiling) {
            return Err("lagoon column exceeds the 128-cell terrain height");
        }
        let spans = if extension.is_empty() {
            extension
        } else {
            extension
                .strip_prefix(b"LGN\x01")
                .filter(|bytes| bytes.len() % 6 == 0)
                .ok_or("invalid lagoon rock spans format")?
        };

        const STONE: u8 = 1;
        let side = WIDTH as usize;
        let mut terrain = Self::default();
        for z0 in (0..depth).step_by(side) {
            for x0 in (0..width).step_by(side) {
                let mut layers = Vec::<Block>::new();
                for z in 0..side {
                    let row = x0 + width * (z0 + z);
                    for (x, &height) in heights[row..row + side].iter().enumerate() {
                        let height = usize::from(height);
                        for y0 in (0..height).step_by(side) {
                            let layer = y0 / side;
                            if layers.len() == layer {
                                layers.push(Block::default());
                            }
                            let block = &mut layers[layer];
                            let count = (height - y0).min(side);
                            for y in 0..count {
                                block.slots[x + side * (y + side * z)] = STONE;
                            }
                            block.occupied += count;
                        }
                    }
                }
                for (y, block) in layers.into_iter().enumerate() {
                    let key = Cell([(x0 / side) as i32, y as i32, (z0 / side) as i32]);
                    terrain.material_counts[STONE as usize] += block.occupied;
                    terrain.blocks.insert(key, block);
                }
            }
        }
        let mut previous = None;
        for span in spans.chunks_exact(6) {
            let column = u32::from_le_bytes([span[0], span[1], span[2], span[3]]) as usize;
            let bottom = span[4];
            let top = span[5];
            let Some(&height) = heights.get(column) else {
                return Err("lagoon rock span outside the horizontal terrain");
            };
            if bottom < height || bottom >= top || usize::from(top) > ceiling {
                return Err("lagoon rock span outside the column's air cells");
            }
            if previous.is_some_and(|(index, end)| column < index || (column == index && bottom < end)) {
                return Err("lagoon rock spans must be ordered and disjoint");
            }
            previous = Some((column, top));
            let x = (column % width) as i32;
            let z = (column / width) as i32;
            for y in bottom..top {
                terrain.insert(Voxel { cell: Cell([x, i32::from(y), z]), material_id: STONE });
            }
        }
        Ok(terrain)
    }
}
