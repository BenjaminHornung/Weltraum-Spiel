use super::{Block, Cell, Terrain, WIDTH};
use crate::sprengplatz::SIZE_CELLS;

impl Terrain {
    pub(crate) fn lagoon(heights: &[u8]) -> Result<Self, &'static str> {
        let [width, ceiling, depth] = SIZE_CELLS.map(|size| size as usize);
        if heights.len() != width * depth {
            return Err("lagoon heightmap must contain 512 x 512 columns");
        }
        if heights.iter().any(|&height| usize::from(height) > ceiling) {
            return Err("lagoon column exceeds the 128-cell terrain height");
        }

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
        Ok(terrain)
    }
}
