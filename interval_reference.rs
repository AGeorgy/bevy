#[test]
#[ignore="GPU"]
fn interval_reference(){
    let mut scene=Fixture::new(256);
    let id=scene.app.world_mut().spawn(Node{width:px(241),height:px(241),border_radius:BorderRadius::all(px(40)),..default()}).id();
    scene.warm_up();
    let mut bytes=Vec::new();
    for dx in [0.,30.] {
        for (i,(start,mid,end)) in [(0.,30.,60.),(-100.,30_f32.next_down(),60.),(0.,30_f32.next_up(),60.),(0.,30_f32.next_down(),60.),(0.,0.,60.),(0.,60.,60.),(-5.,-1.,60.)].into_iter().enumerate(){
            scene.app.world_mut().entity_mut(id).insert(BackgroundGradient::from(RadialGradient{
                shape: RadialGradientShape::Circle(px(60)),
                focal_offset: UiPosition::CENTER.at_px(dx,0.),
                stops:vec![ColorStop::new(Color::WHITE,px(start)), ColorStop::new(Color::srgba(0.,0.,1.,0.5),px(mid)), ColorStop::new(Color::BLACK,px(end))],
                ..default()
            }));
            let shot=scene.capture();
            let x=if dx==0.{150}else{165};
            println!("focus {dx} case {i} alpha {}",shot(x,120)[3]);
            if dx!=0. && i<2 {assert!(shot(x,120)[3].abs_diff(128)<=1);}
            for y in 0..256 {for x in 0..256 {bytes.extend_from_slice(&shot(x,y));}}
        }
    }
    std::fs::write(std::env::var("DUMP").unwrap(),bytes).unwrap();
}
