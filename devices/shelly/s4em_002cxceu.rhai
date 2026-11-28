// Shelly S4EM-002CXCEU — EM Gen4
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).
// Endpoint 1 is the contactor output (state_1), endpoints 2 and 3 the two measuring channels
// (power_2, power_3, ...).

device(#{
    fingerprint: [#{ model_id: "EM", manufacturer_name: "Shelly" }],
    model: "S4EM-002CXCEU",
    vendor: "Shelly",
    description: "EM Gen4",
    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["1"] }),
        electricity_meter(#{ endpoint_names: ["2", "3"], produced_energy: true, ac_frequency: true }),
        force_power_source("Mains (single phase)"),
        shelly::custom_clusters(),
        shelly::wifi_setup(),
        identify(),
    ],
});
