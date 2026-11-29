// Aqara WP-P01D — Smart wall outlet H2 EU
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.plug.aeu001").

device(#{
    zigbee_model: ["lumi.plug.aeu001"],
    model: "WP-P01D",
    vendor: "Aqara",
    description: "Smart wall outlet H2 EU",
    ota: true,

    extend: [
        lumi::zigbee_ota(),
        lumi::on_off(#{ power_outage_memory: "enum" }),
        lumi::power(),
        lumi::electricity_meter(),
        lumi::overload_protection(),
        lumi::led_indicator(),
        lumi::button_lock(),
        binary(#{ name: "charging_protection", cluster: "manuSpecificLumi", attribute: #{ id: 0x0202, type: 0x10 }, value_on: ["ON", 1], value_off: ["OFF", 0], description: "Turn off the outlet if the power is below the set limit for half an hour", access: access::ALL, manufacturer_code: lumi::MANUFACTURER_CODE }),
        numeric(#{ name: "charging_limit", cluster: "manuSpecificLumi", attribute: #{ id: 0x0206, type: 0x39 }, value_min: 0.1, value_max: 2, value_step: 0.1, unit: "W", description: "Charging protection power limit", access: access::ALL, manufacturer_code: lumi::MANUFACTURER_CODE }),
    ],
});
