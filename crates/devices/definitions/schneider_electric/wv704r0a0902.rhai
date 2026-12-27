// Schneider Electric WV704R0A0902 — Wiser radiator thermostat
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "WV704R0A0902").

import "local";

device(#{
    zigbee_model: ["iTRV"],
    model: "WV704R0A0902",
    vendor: "Schneider Electric",
    description: "Wiser radiator thermostat",
    ota: true,

    exposes: [
        e::climate().with_setpoint("occupied_heating_setpoint", 5, 30, 0.5, access::ALL).with_local_temperature(access::STATE, "Current temperature measured on the device").with_running_state(["idle", "heat"], access::STATE, "The current running state").with_pi_heating_demand(access::STATE),
        e::battery(),
        e::battery_voltage(),
        e::enum_("keypad_lockout", access::ALL, ["unlock", "lock1", "lock2"]).with_description("Enables/disables physical input on the device"),
    ],

    from_zigbee: [fz::thermostat(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3200 } }), fz::hvac_user_interface(), local::fz_wiser_device_info()],
    to_zigbee: [tz::thermostat_occupied_heating_setpoint(), tz::thermostat_keypad_lockout()],

    extend: [
        custom_cluster("wiserDeviceInfo", 65027, #{ "deviceInfo": #{ id: 32, type: 66, write: true } }),
    ],

    configure: [
        reporting::battery_voltage(#{ endpoint: 1 }),
        reporting::thermostat_temperature(#{ endpoint: 1 }),
        reporting::thermostat_occupied_heating_setpoint(#{ endpoint: 1 }),
        reporting::thermostat_pi_heating_demand(#{ endpoint: 1 }),
        zcl::report("hvacUserInterfaceCfg", "keypadLockout", 60, 3600, 1, #{ endpoint: 1 }),
    ],
});
