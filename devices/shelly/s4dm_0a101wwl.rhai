// Shelly S4DM-0A101WWL — Dimmer Gen4 (also "Dimmer US")
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).
// Wi-Fi setup over Shelly's custom cluster on endpoint 239 (profile 0xC001) is native.

device(#{
    fingerprint: [
        #{ model_id: "Dimmer", manufacturer_name: "Shelly" },
        #{ model_id: "Dimmer US", manufacturer_name: "Shelly" },
    ],
    model: "S4DM-0A101WWL",
    vendor: "Shelly",
    description: "Dimmer Gen4",
    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
        shelly::custom_clusters(),
        shelly::wifi_setup(),
        identify(),
    ],
});
