// Tuya TS0201-z — Temperature & Humidity Sensor (pvvx/ZigbeeTLc)
// Port of the zigbee-herdsman-converters definition (src/devices/zigbeetlc.ts, "TS0201-z").

device(#{
    // "TH03-z": from ZHA (zhaquirks/custom/telink.py, zha-quirks 2.6.0), not in zigbee2mqtt.
    zigbee_model: ["TS0201-z", "TS0201-bz", "TH03Z-z", "TH03Z-bz", "ZTH01-z", "ZTH01-bz", "ZTH02-z", "ZTH02-bz", "ZY-ZTH02-z", "TH03-z"],
    model: "TS0201-z",
    vendor: "Tuya",
    description: "Temperature & Humidity Sensor (pvvx/ZigbeeTLc)",
    ota: true,

    extend: [
        temperature(#{ reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 10 } }),
        humidity(),
        numeric(#{ name: "temperature_calibration", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 256, type: 41 }, description: "Offset to add/subtract to the reported temperature (default 0°C).", unit: "°C", value_min: -50, value_max: 50, value_step: 0.01, scale: 100 }),
        numeric(#{ name: "humidity_calibration", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 257, type: 41 }, description: "Offset to add/subtract to the reported relative humidity (default 0%).", unit: "%", value_min: -50, value_max: 50, value_step: 0.01, scale: 100 }),
        numeric(#{ name: "measurement_interval", cluster: "hvacUserInterfaceCfg", attribute: #{ id: 263, type: 32 }, description: "Configure sensor measurement interval (default 10 seconds).", unit: "s", value_min: 3, value_max: 255 }),
        battery(#{ voltage: true }),
    ],
});
