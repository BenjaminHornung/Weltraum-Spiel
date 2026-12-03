use super::{BEDROCK_COLUMN, Block, Cell, ROCK, Terrain, Voxel, WIDTH, material_slot_digest};
use crate::material::{COUNT, SAND, STONE};
use crate::sprengplatz::SIZE_CELLS;

fn ground_slot(material: u8, column: bool) -> u8 {
    // Sand loses its anchoring when vertical support is interrupted.
    material | if column { BEDROCK_COLUMN } else { 0 } | if material == SAND { 0 } else { ROCK }
}

impl Terrain {
    pub(crate) fn heightfield(data: &[u8], base: u8) -> Result<Self, &'static str> {
        if base == 0 || usize::from(base) >= COUNT {
            return Err("unknown solid heightfield material");
        }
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

        let column_slot = ground_slot(base, true);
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
                                let index = x + side * (y + side * z);
                                block.slots[index] = column_slot;
                                block.occupancy[index / 8] |= 1 << (index % 8);
                                block.material_digest ^= material_slot_digest(index, base);
                            }
                            block.occupied += count;
                        }
                    }
                }
                for (y, block) in layers.into_iter().enumerate() {
                    let key = Cell([(x0 / side) as i32, y as i32, (z0 / side) as i32]);
                    terrain.material_counts[base as usize] += block.occupied;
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
                terrain.insert_ground(Voxel { cell: Cell([x, i32::from(y), z]), material_id: STONE });
            }
        }
        Ok(terrain)
    }

    pub(crate) fn material_columns(offsets: &[u32], runs: &[u32], palette: &[u8]) -> Result<Self, &'static str> {
        let [width, height, depth] = SIZE_CELLS.map(|n| n as usize);
        if offsets.len() != width * depth + 1 || offsets[0] != 0
            || offsets.last().copied().unwrap() as usize != runs.len()
        {
            return Err("invalid material column offsets");
        }
        if palette.first() != Some(&0) || palette.len() > 256 || palette.iter().any(|&id| usize::from(id) >= COUNT) {
            return Err("invalid material column palette");
        }
        let side = WIDTH as usize;
        let mut terrain = Self::default();
        for (index, limits) in offsets.windows(2).enumerate() {
            let column = runs.get(limits[0] as usize..limits[1] as usize).ok_or("invalid material column range")?;
            let x = index % width;
            let z = index / width;
            let mut bottom = 0;
            let mut grounded = true;
            for &run in column {
                let top = (run >> 8) as usize;
                let source = (run & 255) as usize;
                let &id = palette.get(source).ok_or("unmapped column material")?;
                if top <= bottom || top > height {
                    return Err("material run ends outside its column or out of order");
                }
                if source == 0 {
                    grounded = false;
                } else {
                    if id == 0 {
                        return Err("solid column material maps to air");
                    }
                    let slot = ground_slot(id, grounded);
                    terrain.material_counts[id as usize] += top - bottom;
                    while bottom < top {
                        let end = top.min((bottom / side + 1) * side);
                        let key = Cell([(x / side) as i32, (bottom / side) as i32, (z / side) as i32]);
                        let block = terrain.blocks.entry(key).or_default();
                        for y in bottom..end {
                            let index = x % side + side * (y % side + side * (z % side));
                            block.slots[index] = slot;
                            block.occupancy[index / 8] |= 1 << (index % 8);
                            block.material_digest ^= material_slot_digest(index, id);
                        }
                        block.occupied += end - bottom;
                        bottom = end;
                    }
                }
                bottom = top;
            }
            if bottom != height {
                return Err("material column does not cover its full height");
            }
        }
        Ok(terrain)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stability::StabilitySearch;
    use crate::structure::{Changes, Face};
    use crate::work::WorkBudget;
    use crate::World;

    #[test]
    fn bulk_import_publishes_all_occupied_cells() {
        let [width, height, depth] = SIZE_CELLS.map(|n| n as usize);
        let mut heights = vec![0; width * depth];
        heights[15] = 17;
        heights[16 + 16 * width] = 2;
        let mut offsets = vec![0];
        let mut runs = Vec::new();
        for &top in &heights {
            if top > 0 {
                runs.push((u32::from(top) << 8) | 1);
            }
            runs.push((height as u32) << 8);
            offsets.push(runs.len() as u32);
        }
        let occupied = (0..17).map(|y| Cell([15, y, 0]))
            .chain((0..2).map(|y| Cell([16, y, 16])));
        for (name, mut world) in [
            ("heightfield", World::heightfield(7, &heights, STONE).unwrap()),
            ("material columns", World::material_columns(7, &offsets, &runs, &[0, STONE]).unwrap()),
        ] {
            let blocks = world.take_changes().blocks;
            let published: usize = blocks.iter().flat_map(|block| block.bits.iter())
                .map(|bits| bits.count_ones() as usize).sum();
            assert_eq!(world.step().initial_cells, 19, "{name}");
            assert_eq!(published, 19, "{name}");
            for cell in occupied.clone() {
                let block = blocks.iter().find(|block| block.key == cell.block().0).unwrap();
                let index = cell.index();
                assert_ne!(block.bits[index / 8] & (1 << (index % 8)), 0, "{name}: {cell:?}");
            }
        }
    }

    #[test]
    fn material_updates_preserve_occupied_replacements_uniform_blocks_and_empty_blocks() {
        let mut terrain = Terrain::default();
        terrain.track_material_changes();
        for cell in super::super::cells(Cell([0; 3]), Cell([WIDTH; 3])) {
            terrain.insert_ground(Voxel { cell, material_id: STONE });
        }
        let full = terrain.take_material_blocks();
        assert_eq!(full.keys, [0, 0, 0]);
        assert_eq!(full.offsets, [0, 1]);
        assert_eq!(full.values, [STONE]);
        let before = terrain.block_bits(Cell([0; 3]));
        let cell = Cell([1, 2, 3]);
        terrain.weld_insert(Voxel { cell, material_id: SAND });
        let mixed = terrain.take_material_blocks();
        assert_eq!(before, terrain.block_bits(Cell([0; 3])));
        assert_eq!(mixed.offsets, [0, 4096]);
        assert_eq!(mixed.values[cell.index()], SAND);
        assert_eq!(mixed.values.iter().filter(|&&id| id == STONE).count(), 4095);
        for cell in super::super::cells(Cell([0; 3]), Cell([WIDTH; 3])) {
            assert!(terrain.remove(cell));
        }
        let empty = terrain.take_material_blocks();
        assert_eq!(empty.offsets, [0, 1]);
        assert_eq!(empty.values, [0]);
        assert!(terrain.take_material_blocks().values.is_empty());
    }

    #[test]
    fn lagoon_rock_ledge_supports_building_until_its_last_terrain_face_opens() {
        let [width, _, depth] = SIZE_CELLS;
        let mut data = vec![0; (width * depth) as usize];
        data[15] = 17;
        data.extend_from_slice(b"LGN\x01");
        for column in 16_u32..=18 {
            data.extend_from_slice(&column.to_le_bytes());
            data.extend_from_slice(&[16, 17]);
        }
        let mut terrain = Terrain::heightfield(&data, STONE).unwrap();
        let built = Cell([18, 17, 0]);
        terrain.insert(Voxel { cell: built, material_id: 1 });
        let assess = |terrain: &Terrain| {
            StabilitySearch::from_seeds(vec![built], 17_845_293)
                .advance(terrain, &mut WorkBudget::new(usize::MAX), None)
                .unwrap()
        };
        let supported = assess(&terrain);
        assert!(supported.faces.is_empty());
        assert_eq!(supported.unsupported_cells, 0);

        terrain.apply(&Changes {
            released_faces: vec![Face { lower: Cell([15, 16, 0]), axis: 0 }],
            ..Changes::default()
        });
        assert_eq!(assess(&terrain).unsupported_cells, 4);
    }
}
