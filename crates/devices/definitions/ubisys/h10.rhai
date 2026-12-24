// Ubisys H10 — Heatingcontrol 10-Way
// Port of the zigbee-herdsman-converters definition (src/devices/ubisys.ts, "H10").

import "local";

device(#{
    zigbee_model: ["H10"],
    model: "H10",
    vendor: "Ubisys",
    description: "Heatingcontrol 10-Way",
    ota: true,

    exposes: exposes(),

    // meta.thermostat.dontMapPIHeatingDemand
    from_zigbee: [fz::on_off(), fz::thermostat(#{ dont_map_pi_heating_demand: true }), fz::thermostat_weekly_schedule()],
    to_zigbee: [tz::on_off(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_unoccupied_heating_setpoint(),
                tz::thermostat_occupied_cooling_setpoint(), tz::thermostat_unoccupied_cooling_setpoint(),
                tz::thermostat_local_temperature(), tz::thermostat_system_mode(), tz::thermostat_weekly_schedule(),
                tz::thermostat_clear_weekly_schedule(), tz::thermostat_running_mode(),
                tz::thermostat_pi_heating_demand()],
    endpoints: [["th1", 1], ["th2", 2], ["th3", 3], ["th4", 4], ["th5", 5], ["th6", 6], ["th7", 7], ["th8", 8],
                ["th9", 9], ["th10", 10], ["l1", 11], ["l2", 12], ["l3", 13], ["l4", 14], ["l5", 15], ["l6", 16],
                ["l7", 17], ["l8", 18], ["l9", 19], ["l10", 20], ["default", 21]],
    multi_endpoint: true,

    extend: [local::thermostat_cluster(), local::level_ctrl_cluster()],

    configure: configure(),
});

// a switch per heater / cooler output (l1..l10), a climate per thermostat (th1..th10)
fn exposes() {
    let exposes = [];
    for i in 1..=10 {
        exposes.push(e::switch_().with_endpoint(`l${i}`));
    }
    for i in 1..=10 {
        exposes.push(e::climate()
            .with_endpoint(`th${i}`)
            .with_system_mode(["off", "heat", "cool"], access::ALL)
            .with_running_mode(["off", "heat", "cool"])
            .with_setpoint("occupied_heating_setpoint", 7, 30, 0.5)
            .with_local_temperature()
            .with_pi_heating_demand(access::STATE_GET));
    }
    exposes
}

fn configure() {
    let actions = [];
    // endpoints 1-10 are thermostats (fz / tz.thermostat and friends don't seem to support
    // multiEndpoint)
    for ep in 1..=10 {
        let on = #{ endpoint: ep };
        actions += [
            zcl::bind("hvacThermostat", on),
            zcl::report("hvacThermostat", "systemMode", 10, 3600, (), on),
            zcl::report("hvacThermostat", "localTemp", 0, 3600, 50, on),
            zcl::report("hvacThermostat", "occupiedHeatingSetpoint", 0, 3600, 50, on),
            zcl::report("hvacThermostat", "occupiedCoolingSetpoint", 0, 3600, 50, on),
            zcl::report("hvacThermostat", "pIHeatingDemand", 15, 3600, 1, on),
            zcl::report("hvacThermostat", "pICoolingDemand", 15, 3600, 1, on),
        ];
    }
    // endpoints 11-20 are on/off switches
    for ep in 11..=20 {
        let on = #{ endpoint: ep };
        actions += [zcl::bind("genOnOff", on), zcl::report("genOnOff", "onOff", 0, 3600, 0, on)];
    }
    actions
}
