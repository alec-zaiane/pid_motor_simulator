## PID Simulator
This project simulates a motor and PID controller for it

How to install:
- install `rustup`
- `cargo run --release`

### UI
The UI is separated into three sections
- Motor/PID settings:
    - Used to control physical motor parameters (max power, drag, angular moment)
    - Used to control PID weights
- Event Creator:
    - Used to create a new event in the timeline
    - Use the slider to choose when on the timeline it happens, then choose the target type and value
    - Finally, click "Create event" to add it to the timeline
- Simulation Plot
    - Shows the motor's evolution over time with
        - Position (Red)
        - Velocity (Blue)
        - Applied Power (Green)
    - Events are shown with vertical ticks at the time where they happen, in the colour of their target
        - Position targets are red
        - Velocity targets are blue

To Reset the UI, Restart the app

### Architecture
Motor logic is in `physical_motor.rs`
Motor controller logic is in `motor_controller.rs`
PID logic is in `pid_controller.rs`

A `MotorController` holds a `PhysicalMotor` and `Target`, and is in charge of moving the `PhysicalMotor` to the target by using one of the `PidController`s that it owns (chosen based on the `Target`'s type)

Simulation is handled by the `SimulatorState::simulate()` function, which simulates a motor over a specified timespan, the `SimulatorState` holds multiple `SimulatorEvent`s which dictate when the controller's `Target` should change.

