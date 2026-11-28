// SONOFF SNZB-04 — Contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).
// Fully built from native extends; `ewelink_battery` shows composing them in Rhai.

// herdsman `ewelinkBattery()`: 3600/7200 reporting prevents disconnects
fn ewelink_battery() {
    battery(#{
        voltage: true,
        voltage_reporting: true,
        percentage_reporting_config: #{ min: 3600, max: 7200, change: 2 },
        voltage_reporting_config: #{ min: 3600, max: 7200, change: 100 },
    })
}

device(#{
    // ModelID is from the temperature/humidity sensor (SNZB-02) but this is SNZB-04
    // (Koenkk/zigbee-herdsman-converters#1449)
    fingerprint: [#{
        type: "EndDevice", manufacturer_name: "eWeLink", model_id: "TH01",
        endpoints: [#{ id: 1, profile_id: 260, device_id: 1026, input_clusters: [0, 3, 1280, 1], output_clusters: [3] }],
    }],
    zigbee_model: ["DS01", "SNZB-04", "CK-TLSR8656-SS5-01(7003)"],
    model: "SNZB-04",
    vendor: "SONOFF",
    description: "Contact sensor",
    white_label: [
        #{ vendor: "eWeLink", model: "SNZB-04_eWeLink", fingerprint: [#{ model_id: "SNZB-04", manufacturer_name: "eWeLink" }] },
        #{ vendor: "eWeLink", model: "CK-TLSR8656-SS5-01(7003)", fingerprint: [#{ model_id: "CK-TLSR8656-SS5-01(7003)", manufacturer_name: "eWeLink" }] },
        // tuya.whitelabel(...)
        #{ vendor: "Tuya", model: "WL-19DWZ", description: "Contact sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_n2egfsli" }] },
        #{ vendor: "zbeacon", model: "DS01", description: "Contact sensor", fingerprint: [#{ manufacturer_name: "zbeacon" }, #{ manufacturer_name: "Zbeacon" }] },
    ],
    extend: [
        ewelink_battery(),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "battery_low"] }),
    ],
});
