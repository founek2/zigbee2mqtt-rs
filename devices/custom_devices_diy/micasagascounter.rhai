// Custom devices (DiY) MiCASAGasCounter — Zigbee Gas counter
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "MiCASAGasCounter").

device(#{
    zigbee_model: ["MiCASAGasCounter"],
    model: "MiCASAGasCounter",
    vendor: "Custom devices (DiY)",
    description: "Zigbee Gas counter",
    publish_duplicate_transaction: true,
    ota: true,

    extend: [
        gas_meter(#{ cluster: "metering", power: false }),
        battery(#{ voltage: true, low_status: true }),
        custom_cluster("seMetering", 1794, #{ "setSummationDelivered": #{ id: 61440, type: 37, manufacturer_code: 34952 } }),
        numeric(#{ name: "gas_counter_set", cluster: "seMetering", attribute: "setSummationDelivered", description: "Write absolute gas meter value", access: "SET", value_min: 0, value_max: 281474976710655 }),
    ],
});
