// Develco FLSZB-110 — Flood alarm device 
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "FLSZB-110").

device(#{
    zigbee_model: ["FLSZB-110"],
    model: "FLSZB-110",
    vendor: "Develco",
    description: "Flood alarm device ",
    ota: true,
    endpoints: #{ "default": 35 },

    exposes: [
        e::battery_low(),
        e::tamper(),
        e::water_leak(),
    ],

    from_zigbee: [fz::ias_water_leak_alarm_1()],

    extend: [
        develco::gen_basic_cluster(),
        develco::read_gen_basic_primary_versions(),
        temperature(),
        battery(#{ voltage_to_percentage: #{ min: 2800, max: 3000 }, percentage: true, voltage: true, low_status: false, voltage_reporting: true, percentage_reporting: false }),
    ],
});
