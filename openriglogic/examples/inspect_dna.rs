use std::env;
use std::time::Instant;

use openriglogic::{Configuration, DataLayer, DnaReader, RigLogic};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dna_path = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Usage: cargo run --example inspect_dna -- <path/to/character.dna>");
        std::process::exit(2);
    });

    println!("OpenRigLogic C++ version: {}", openriglogic::version());
    let dna = DnaReader::from_file(&dna_path, DataLayer::All)?;
    println!("Character: {}", dna.name());
    println!(
        "LODs: {} | Units: {:?} / {:?}",
        dna.lod_count(),
        dna.translation_unit(),
        dna.rotation_unit()
    );
    println!(
        "Controls: {} GUI, {} Raw | Joints: {} | BlendShapes: {} | Meshes: {}",
        dna.gui_control_count(),
        dna.raw_control_count(),
        dna.joint_count(),
        dna.blendshape_channel_count(),
        dna.mesh_count()
    );

    let rl = RigLogic::new(&dna, &Configuration::default())?;
    let mut inst = rl.create_instance()?;

    let iters = 1000u32;
    let t0 = Instant::now();
    for step in 0..iters {
        let v = (step as f32 / iters as f32).sin().abs();
        if inst.raw_control_count() > 0 {
            inst.set_raw_control(0, v);
        }
        inst.calculate();
    }
    let dt = t0.elapsed();
    println!(
        "Evaluated {iters} frames in {:.2?} ({:.1} us/frame) | outputs: {} joints, {} blendshapes, {} maps",
        dt,
        dt.as_secs_f64() * 1e6 / iters as f64,
        inst.joint_outputs().len(),
        inst.blendshape_outputs().len(),
        inst.animated_map_outputs().len()
    );

    Ok(())
}
