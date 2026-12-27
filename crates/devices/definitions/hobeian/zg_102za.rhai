// HOBEIAN ZG-102ZA — Door/window sensor
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-102ZA").

device(#{
    zigbee_model: ["ZG-102Z"],
    model: "ZG-102ZA",
    vendor: "HOBEIAN",
    description: "Door/window sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery(#{ voltage_to_percentage: "3V_1500_2800" }), fz::ias_contact_alarm_1_report()],

    configure: [
        zcl::attempt([
            zcl::bind("genPowerCfg", #{ endpoint: 1 }),
            reporting::battery_percentage_remaining(#{ endpoint: 1 }),
            reporting::battery_voltage(#{ endpoint: 1 }),
        ]),
        zcl::unbind_if_bound("genPollCtrl", #{ endpoint: 1 }),
    ],
});
