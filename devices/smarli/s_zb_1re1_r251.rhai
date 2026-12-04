// smarli. S-ZB-1RE1-R251 — relay
// Port of the zigbee-herdsman-converters definition (src/devices/smarli.ts, "S-ZB-1RE1-R251").

device(#{
    zigbee_model: ["S-ZB-1RE1-R251"],
    model: "S-ZB-1RE1-R251",
    vendor: "smarli.",
    description: "relay",

    extend: [
        identify(),
        commands_scenes(#{ endpoint_names: ["1", "2"] }),
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["1", "2"], configure_reporting: true }),
        electricity_meter(#{ endpoint_names: ["3"] }),
    ],
});
