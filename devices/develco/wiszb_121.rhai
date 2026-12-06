// Develco WISZB-121 — Window sensor
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "WISZB-121").

device(#{
    zigbee_model: ["WISZB-121"],
    model: "WISZB-121",
    vendor: "Develco",
    description: "Window sensor",
    ota: true,
    endpoints: #{ "default": 35 },

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1()],

    extend: [
        develco::gen_basic_cluster(),
        develco::read_gen_basic_primary_versions(),
        battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 }, percentage: true, voltage: true, low_status: false, voltage_reporting: true, percentage_reporting: false }),
    ],
});
