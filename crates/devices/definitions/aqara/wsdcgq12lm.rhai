// Aqara WSDCGQ12LM — Temperature and humidity sensor T1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.sensor_ht.agl02").

device(#{
    zigbee_model: ["lumi.sensor_ht.agl02"],
    model: "WSDCGQ12LM",
    vendor: "Aqara",
    description: "Temperature and humidity sensor T1",
    version: "0.0.1",
    white_label: [
        #{ vendor: "Aqara", model: "TH-S02D" },
        #{ vendor: "Yandex", model: "YNDX-00523" },
    ],
    ota: true,

    exposes: [e::device_temperature(), e::power_outage_count(false)],

    from_zigbee: [lumi::fz_specific()],

    extend: [
        lumi::manu_specific_cluster(),
        temperature(),
        humidity(),
        // the more precise scaledValue when the device reports it
        pressure(#{ reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 5 }, from_zigbee: lumi::fz_pressure() }),
        // Device doesn't support batteryPercentageRemaining, percentage is calculated from voltage
        battery(#{ voltage: true, voltage_reporting: true, percentage_reporting: false, voltage_to_percentage: #{ min: 2850, max: 3000 } }),
        quirk_checkin_interval("1_HOUR"),
        lumi::zigbee_ota(),
    ],
});
