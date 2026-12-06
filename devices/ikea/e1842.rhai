// IKEA E1842 — KNYCKLAN electronic dishwasher shut-off unit
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E1842").

device(#{
    zigbee_model: ["KNYCKLAN receiver"],
    model: "E1842",
    vendor: "IKEA",
    description: "KNYCKLAN electronic dishwasher shut-off unit",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        on_off(),
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1"] }),
        identify(),
    ],
});
