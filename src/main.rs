mod parse;
mod pulse_modules;

use std::collections::VecDeque;

fn main() -> anyhow::Result<()> {
    let mut modules = parse::get_pulse_modules("input.txt")?;
    let mut low_pulse_count = 0;
    let mut high_pulse_count = 0;
    let mut pulse_queue = VecDeque::new();
    // "push the button" 1000 times
    for _ in 1..=1000 {
        pulse_queue.push_back((
            String::from("broadcaster"),
            pulse_modules::Pulse::Low,
            String::from("button"),
        ));

        while let Some((curr_module, pulse, sender)) = pulse_queue.pop_front() {
            match pulse {
                pulse_modules::Pulse::High => high_pulse_count += 1,
                pulse_modules::Pulse::Low => low_pulse_count += 1,
            };

            let Some(module) = modules.get_mut(&curr_module) else {
                continue;
            };

            let next_pulse = module.get_next_pulse(&pulse, &sender);

            match next_pulse {
                Some(next_pulse) => {
                    pulse_queue.extend(
                        module
                            .get_dest_modules()
                            .iter()
                            .map(|dest_mod| (dest_mod.clone(), next_pulse, curr_module.clone())),
                    );
                }
                None => continue,
            }
        }
    }

    dbg!(low_pulse_count);
    dbg!(high_pulse_count);
    dbg!(low_pulse_count * high_pulse_count);

    Ok(())
}
