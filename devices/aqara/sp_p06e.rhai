// Aqara SP-P06E — Outdoor plug H2 EU
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.plug.aeu006").

device(#{
    zigbee_model: ["lumi.plug.aeu006"],
    model: "SP-P06E",
    vendor: "Aqara",
    description: "Outdoor plug H2 EU",
    ota: true,

    extend: [
        lumi::zigbee_ota(),
        lumi::on_off(#{ power_outage_memory: "enum", device_temperature: false }),
        electricity_meter(#{ cluster: "electrical", power: #{ divisor: 1, multiplier: 1 }, voltage: false, current: false }),
        lumi::electricity_meter(#{ voltage: false }),
        lumi::overload_protection(),
        lumi::led_indicator(),
        lumi::flip_indicator_light(),
        lumi::child_lock(),
        binary(#{ name: "charging_protection", cluster: "manuSpecificLumi", attribute: #{ id: 0x0202, type: 0x10 }, value_on: ["ON", 1], value_off: ["OFF", 0], description: "Turn off the plug if the power is below 3W for half an hour", access: access::ALL, manufacturer_code: lumi::MANUFACTURER_CODE }),
        identify(),
    ],
});
