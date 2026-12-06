// Develco HMSZB-110 — Temperature & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "HMSZB-110").

device(#{
    zigbee_model: ["HMSZB-110", "HMSZB-120"],
    model: "HMSZB-110",
    vendor: "Develco",
    description: "Temperature & humidity sensor",
    white_label: [
        #{ vendor: "Frient", model: "HMSZB-120", description: "Temperature & humidity sensor", fingerprint: [#{ model_id: "HMSZB-120" }] },
    ],
    ota: true,
    endpoints: #{ "default": 38 },

    extend: [
        develco::gen_basic_cluster(),
        develco::read_gen_basic_primary_versions(),
        temperature(),
        humidity(),
        battery(#{ voltage_to_percentage: #{ min: 2500, max: 3200 }, percentage: true, voltage: true, low_status: false, voltage_reporting: true, percentage_reporting: false }),
        develco::battery_low_aa(),
    ],
});
