// IKEA E2013 — PARASOLL door/window sensor
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E2013").

device(#{
    zigbee_model: ["PARASOLL Door/Window Sensor"],
    model: "E2013",
    vendor: "IKEA",
    description: "PARASOLL door/window sensor",
    ota: true,

    from_zigbee: [#{ cluster: "65365", types: ["raw"],
           convert: |msg, meta| {
               let raw = msg.data.raw;
               #{ contact: !raw.is_empty() && raw[raw.len() - 1] == 0 }
           } }],

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2]] }),
        bind_cluster(#{ cluster: "ssIasZone", cluster_type: "input", endpoint_names: ["2"] }),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1"], zone_status_reporting: true }),
        identify(#{ is_sleepy: true }),
        battery(#{ voltage: true, voltage_reporting: true }),
    ],
});
