//! A Qt client may retain its pre-tile geometry after submitting a new buffer.

use super::*;

#[test]
fn only_a_matching_root_corrects_stale_geometry() {
    let old = Rectangle::new((0, 0).into(), (640, 480).into());
    let tile = Rectangle::new((0, 0).into(), (576, 810).into());
    assert_eq!(confirmed_tile(old, tile.size, tile), Some(tile.size));
    assert_eq!(confirmed_tile(old, tile.size, old), None);
    let partial = Rectangle::new(old.loc, (576, 480).into());
    assert_eq!(confirmed_tile(old, tile.size, partial), None);
    let inset = Rectangle::new((2, 4).into(), old.size);
    assert_eq!(confirmed_tile(inset, tile.size, tile), None);
    let shifted = Rectangle::new((1, 0).into(), tile.size);
    assert_eq!(confirmed_tile(old, tile.size, shifted), None);
}
