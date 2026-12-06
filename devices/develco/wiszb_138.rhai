// Develco WISZB-138 — Window sensor
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "WISZB-138").

device(#{
    zigbee_model: ["WISZB-138", "GWA1513_WindowSensor"],
    model: "WISZB-138",
    vendor: "Develco",
    description: "Window sensor",
    endpoints: #{ "default": 35 },

    exposes: [
        e::contact(),
        e::battery_low(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1()],

    extend: [
        develco::gen_basic_cluster(),
        develco::read_gen_basic_primary_versions(),
        temperature(),
        battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 }, percentage: true, voltage: true, low_status: false, voltage_reporting: true, percentage_reporting: false }),
    ],
});
