// IKEA E2202 — BADRING water leakage sensor
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E2202").

device(#{
    zigbee_model: ["BADRING Water Leakage Sensor"],
    model: "E2202",
    vendor: "IKEA",
    description: "BADRING water leakage sensor",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        bind_cluster(#{ cluster: "ssIasZone", cluster_type: "input" }),
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1"], zone_status_reporting: true }),
        identify(#{ is_sleepy: true }),
        battery(#{ voltage: true, voltage_reporting: true }),
    ],
});
