// Develco WISZB-120 — Window sensor
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "WISZB-120").

device(#{
    zigbee_model: ["WISZB-120"],
    model: "WISZB-120",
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
        temperature(),
        battery(#{ percentage: true, voltage: true, low_status: false, voltage_reporting: true, percentage_reporting: true }),
    ],
});
