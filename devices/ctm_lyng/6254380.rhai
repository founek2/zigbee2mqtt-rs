// CTM Lyng 6254380 — 2.0 Stove guard
// Port of the zigbee-herdsman-converters definition (src/devices/ctm.ts, "6254380").

device(#{
    zigbee_model: ["mKomfy 2.0"],
    model: "6254380",
    vendor: "CTM Lyng",
    description: "2.0 Stove guard",

    extend: [
        numeric(#{ name: "device_temperature", cluster: "genDeviceTempCfg", attribute: "currentTemperature", reporting: false, description: "Temperature of the device", unit: "°C", access: "STATE_GET", entity_category: "diagnostic" }),
        ias_zone_alarm(#{ zone_type: "generic", manufacturer_zone_attributes: [#{ bit: 0, name: "high_temperature", value_on: true, value_off: false, description: "Stove guard detected high hemperature" }, #{ bit: 1, name: "power_cut_off", value_on: true, value_off: false, description: "Power to stove disconnected" }], zone_attributes: ["tamper", "battery_low"] }),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
