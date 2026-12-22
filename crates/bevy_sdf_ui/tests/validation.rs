//! Runtime inputs must obey the same rules as typed edits.
use bevy_sdf::RingSize;
use bevy_sdf_ui::replace_ring_sizes;

#[test]
fn reflected_batch_rejects_all_on_one_bad_edit() {
    let before = [RingSize::new(4., 2.).unwrap(); 2];
    let mut sizes = before;
    let valid = [6_f32, 3.];
    let invalid = [2_f32, 3.];
    assert!(replace_ring_sizes(&mut sizes, &[&valid, &invalid]).is_err());
    assert_eq!(sizes, before);
    assert!(replace_ring_sizes(&mut sizes, &[&valid, &true]).is_err());
    assert_eq!(sizes, before);
    replace_ring_sizes(&mut sizes, &[&valid, &valid]).unwrap();
    assert_eq!(sizes, [RingSize::new(6., 3.).unwrap(); 2]);
}
