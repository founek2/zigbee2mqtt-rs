// SONOFF SNZB-02 — Temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    fingerprint: [
        // several firmwares report the modelID of another SONOFF sensor (Koenkk/zigbee2mqtt#4338)
        #{
            type: "EndDevice", manufacturer_name: "eWeLink", model_id: "WB01",
            endpoints: [#{ id: 1, profile_id: 260, device_id: 770, input_clusters: [0, 3, 1026, 1029, 1], output_clusters: [3] }],
        },
        #{
            type: "EndDevice", manufacturer_name: "eWeLink", model_id: "66666",
            endpoints: [#{ id: 1, profile_id: 260, device_id: 770, input_clusters: [0, 3, 1026, 1029, 1], output_clusters: [3] }],
        },
        #{
            type: "EndDevice", manufacturer_name: "eWeLink", model_id: "DS01",
            endpoints: [#{ id: 1, profile_id: 260, device_id: 770, input_clusters: [0, 3, 1026, 1029, 1], output_clusters: [3] }],
        },
        #{ type: "EndDevice", manufacturer_name: "Zbeacon", model_id: "TH01" },
    ],
    zigbee_model: ["TH01", "SNZB-02", "CK-TLSR8656-SS5-01(7014)"],
    model: "SNZB-02",
    vendor: "SONOFF",
    description: "Temperature and humidity sensor",
    white_label: [
        #{ vendor: "eWeLink", model: "RHK08" },
        #{ vendor: "eWeLink", model: "SNZB-02_eWeLink", fingerprint: [#{ model_id: "SNZB-02", manufacturer_name: "eWeLink" }] },
        #{ vendor: "eWeLink", model: "CK-TLSR8656-SS5-01(7014)", fingerprint: [#{ model_id: "CK-TLSR8656-SS5-01(7014)", manufacturer_name: "eWeLink" }] },
        #{ vendor: "Zbeacon", model: "TH01", fingerprint: [#{ model_id: "TH01", manufacturer_name: "Zbeacon" }] },
    ],

    exposes: [e::battery(), e::temperature(), e::humidity(), e::battery_voltage()],

    from_zigbee: [
        // fzLocal.SNZB02_temperature: the sensor sometimes reports strange values (Koenkk/zigbee2mqtt#13640)
        #{
            cluster: "msTemperatureMeasurement",
            types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let t = msg.data.measuredValue / 100.0;
                if t > -33.0 && t < 100.0 { #{ temperature: t } } else { () }
            },
        },
        fz::humidity(),
        fz::battery(),
    ],

    configure: [
        zcl::set_power_source("Battery"),
        zcl::bind("msTemperatureMeasurement"),
        zcl::bind("msRelativeHumidity"),
        zcl::bind("genPowerCfg"),
        zcl::report("msTemperatureMeasurement", "measuredValue", 30, 3600, 20),
        zcl::report("msRelativeHumidity", "measuredValue", 30, 3600, 100),
        reporting::battery_voltage(),
        reporting::battery_percentage_remaining(),
    ],
});
