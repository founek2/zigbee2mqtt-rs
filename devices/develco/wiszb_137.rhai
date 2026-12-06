// Develco WISZB-137 — Vibration sensor
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "WISZB-137").

device(#{
    zigbee_model: ["WISZB-137"],
    model: "WISZB-137",
    vendor: "Develco",
    description: "Vibration sensor",
    endpoints: #{ "default": 38 },

    exposes: [
        e::battery_low(),
        e::binary("vibration", access::STATE, true, false).with_description("Indicates whether the device detected vibration"),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_vibration_alarm_1()],

    extend: [
        develco::gen_basic_cluster(),
        develco::read_gen_basic_primary_versions(),
        temperature(),
        battery(#{ voltage_to_percentage: "3V_2100", percentage: true, voltage: true, low_status: false, voltage_reporting: true, percentage_reporting: false }),
    ],
});
