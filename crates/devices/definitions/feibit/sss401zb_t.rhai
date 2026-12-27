// Feibit SSS401ZB-T — Temperature control panel
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "SSS401ZB-T").

device(#{
    zigbee_model: ["FB56+TMT01ZY1.6"],
    model: "SSS401ZB-T",
    vendor: "Feibit",
    description: "Temperature control panel",

    exposes: [
        e::climate().with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "auto", "cool", "heat", "fan_only", "dry"], access::ALL, "Mode of this device").with_fan_mode(["off", "low", "medium", "high", "on", "auto"], access::ALL, "Mode of the fan").with_setpoint("occupied_heating_setpoint", 5, 30, 0.5, access::ALL).with_setpoint("occupied_cooling_setpoint", 5, 30, 0.5, access::ALL),
        e::switch_(),
    ],

    from_zigbee: [fz::thermostat(), fz::on_off(), fz::fan()],
    to_zigbee: [tz::thermostat_local_temperature(), tz::thermostat_occupied_heating_setpoint(), tz::thermostat_occupied_cooling_setpoint(), tz::thermostat_system_mode(), tz::on_off(), tz::fan_mode()],

    configure: [
        zcl::bind("hvacThermostat", #{ endpoint: 1 }),
        zcl::bind("hvacFanCtrl", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 1 }),
        reporting::thermostat_temperature(#{ endpoint: 1 }),
        reporting::fan_mode(#{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
    ],
});
