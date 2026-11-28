use omnivectors::effects::{EffectStatus, EFFECTS};

fn main() {
    println!("=== OMNIVECTORS | EFFECT CATALOG ===");

    let mut previous = "";

    for effect in EFFECTS {
        if effect.family != previous {
            println!("\n[ {} ]", effect.family.to_uppercase());
            previous = effect.family;
        }

        println!("  {:?} | {}", effect.status, effect.name);
    }

    let implemented = EFFECTS
        .iter()
        .filter(|effect| {
            matches!(
                effect.status,
                EffectStatus::Implemented | EffectStatus::Verified
            )
        })
        .count();

    println!("\n=== REGISTRY SUMMARY ===");
    println!("Registered:  {}", EFFECTS.len());
    println!("Implemented: {}", implemented);
    println!("Remaining:   {}", EFFECTS.len() - implemented);
}
