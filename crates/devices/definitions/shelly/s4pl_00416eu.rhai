// Shelly S4PL-00416EU — Power strip 4 Gen4
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).
// Sockets 1-4 on endpoints 1-4 (state_1, power_1, ...). The LED rings, socket buttons and
// power on behavior are written over RPC (native `shelly::rpc_setup`); the device cannot report
// them back. Reporting changes are reduced to prevent crashes (Koenkk/zigbee2mqtt#31183).

device(#{
    fingerprint: [#{ model_id: "Power Strip", manufacturer_name: "Shelly" }],
    model: "S4PL-00416EU",
    vendor: "Shelly",
    description: "Power strip 4 Gen4",
    version: "0.0.1",
    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["1", "2", "3", "4"] }),
        electricity_meter(#{
            endpoint_names: ["1", "2", "3", "4"],
            ac_frequency: #{ change: 125 },
            current: #{ change: 60 },
            voltage: #{ change: 625 },
            power: #{ change: 6 },
            energy: #{ change: 125000 },
        }),
        shelly::custom_clusters(),
        shelly::rpc_setup(["PowerstripUI", "PowerstripPowerOnBehavior"]),
        shelly::wifi_setup(),
        identify(),
    ],
});
