// Shelly S4PL-00116US — Plug US Gen4
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).
// Wi-Fi setup over Shelly's custom cluster on endpoint 239 (profile 0xC001) is native.

device(#{
    fingerprint: [#{ model_id: "Plug US", manufacturer_name: "Shelly" }],
    model: "S4PL-00116US",
    vendor: "Shelly",
    description: "Plug US Gen4",
    extend: [
        on_off(#{ power_on_behavior: false }),
        electricity_meter(),
        shelly::custom_clusters(),
        shelly::wifi_setup(),
        identify(),
    ],
});
