use std::thread;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Waypoint {
    x: u32,
    y: u32,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ErrorCode {
    SignalLost,
    CollisionDetected,
    PowerLow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MachineState {
    Idle,
    Moving(Waypoint),
    Charging,
    Error(ErrorCode),
}

#[derive(Debug)]
pub struct MachineStateController {
    id: u32,
    state: MachineState,
    location: Waypoint,
    battery_level: u8,
}

impl MachineStateController {
    pub fn new(id: u32, start_x: u32, start_y: u32) -> Self {
        MachineStateController {
            id,
            state: MachineState::Idle,
            battery_level: 100,
            location: Waypoint {
                x: start_x,
                y: start_y,
            },
        }
    }

    // A method to manually set the state for testing
    pub fn set_state(&mut self, new_state: MachineState) {
        self.state = new_state;
    }

    pub fn tick(&mut self) {
        let current_state = self.state.clone();

        match current_state {
            MachineState::Idle => {
                if self.battery_level == 0 {
                    print!("battery low plug to charger");
                } else {
                    print!("waiting for task");
                }
            }
            MachineState::Moving(target) => {
                // checking battery health to avoid failure. lalala
                if self.battery_level == 0 {
                    println!("Machine {} ran out of power!", self.id);
                    self.state = MachineState::Error(ErrorCode::PowerLow);
                    return; // Stop processing this tick
                }

                // if the goal completed
                if self.location == target {
                    println!("Machine {} has arrived at {:?}!", self.id, target);
                    self.state = MachineState::Idle;
                } else {
                    println!(
                        "Machine {} is moving from {:?} to {:?}",
                        self.id, self.location, target
                    );

                    if self.location.x < target.x {
                        self.location.x += 1;
                    } else if self.location.x > target.x {
                        self.location.x -= 1;
                    } else if self.location.y < target.y {
                        self.location.y += 1;
                    } else if self.location.y > target.y {
                        self.location.y -= 1;
                    }

                    // reduce battery after moving
                    self.battery_level -= 1;

                    // warning for low battery
                    if self.battery_level > 0 && self.battery_level <= 20 {
                        println!(
                            "Warning: Battery for machine {} is low ({}%)",
                            self.id, self.battery_level
                        );
                    }
                }
            }
            MachineState::Charging => {
                if self.battery_level >= 100 {
                    self.battery_level = 100;
                    println!("Machine {} is fully charged.", self.id);
                    self.state = MachineState::Idle;
                } else {
                    println!(
                        "Machine {} is charging... ({}%)",
                        self.id, self.battery_level
                    );
                    self.battery_level += 5;
                }
            }
            MachineState::Error(_error) => {}
        }
    }
}

fn main() {
    let mut machine = MachineStateController::new(1, 0, 0);

    // appoint
    let target_waypoint = Waypoint { x: 50, y: 50 };
    let numb = target_waypoint.x + target_waypoint.y;
    machine.set_state(MachineState::Moving(target_waypoint));

    println!("Starting simulation...");
    for i in 0..numb {
        println!("--- Tick {} ---", i);
        println!(
            "State: {:?}, Location: {:?}, Battery: {}%",
            machine.state, machine.location, machine.battery_level
        );

        machine.tick();

        if let MachineState::Error(_) = machine.state {
            println!("Machine has entered an error state. Halting simulation.");
            break;
        }

        if machine.state == MachineState::Idle {
            println!("Machine is idle. Simulation complete.");
            break;
        }

        thread::sleep(Duration::from_millis(500));
    }
    println!("--- Simulation finished ---");
    println!(
        "Final State: {:?}, Final Location: {:?}, Final Battery: {}%",
        machine.state, machine.location, machine.battery_level
    );
}
