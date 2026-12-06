// Shelly S4SN-0071A — Flood Gen 4 (white label: S4SN-0071Z Flood S Gen 4)
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).
// shellyCustomClusters() only declares Shelly's RPC / WiFi setup clusters here (no exposes).

device(#{
    fingerprint: [
        #{ model_id: "Flood", manufacturer_name: "Shelly" },
        #{ model_id: "Flood S", manufacturer_name: "Shelly" },
    ],
    model: "S4SN-0071A",
    vendor: "Shelly",
    description: "Flood Gen 4",
    white_label: [#{
        vendor: "Shelly",
        model: "S4SN-0071Z",
        description: "Flood S Gen 4",
        fingerprint: [#{ model_id: "Flood S", manufacturer_name: "Shelly" }],
    }],
    extend: [
        battery(#{ percentage_reporting_config: false }),
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "tamper", "battery_low", "trouble"] }),
        custom_cluster("shellyRPCCluster", 0xfc01, #{
            data: #{ id: 0x0000, type: "char_str", manufacturer_code: 0x1490 },
            txCtl: #{ id: 0x0001, type: "uint32", manufacturer_code: 0x1490 },
            rxCtl: #{ id: 0x0002, type: "uint32", manufacturer_code: 0x1490 },
        }, #{ manufacturer_code: 5264 }),
        custom_cluster("shellyWiFiSetupCluster", 0xfc02, #{
            status: #{ id: 0x0000, type: "char_str", manufacturer_code: 0x1490 },
            ip: #{ id: 0x0001, type: "char_str", manufacturer_code: 0x1490 },
            actionCode: #{ id: 0x0002, type: "uint8", manufacturer_code: 0x1490 },
            dhcp: #{ id: 0x0003, type: "bool", manufacturer_code: 0x1490 },
            enabled: #{ id: 0x0004, type: "bool", manufacturer_code: 0x1490 },
            ssid: #{ id: 0x0005, type: "char_str", manufacturer_code: 0x1490 },
            password: #{ id: 0x0006, type: "char_str", manufacturer_code: 0x1490 },
            staticIp: #{ id: 0x0007, type: "char_str", manufacturer_code: 0x1490 },
            netMask: #{ id: 0x0008, type: "char_str", manufacturer_code: 0x1490 },
            gateway: #{ id: 0x0009, type: "char_str", manufacturer_code: 0x1490 },
            nameServer: #{ id: 0x000a, type: "char_str", manufacturer_code: 0x1490 },
        }, #{ manufacturer_code: 5264 }),
        identify(#{ is_sleepy: true }),
    ],
});
