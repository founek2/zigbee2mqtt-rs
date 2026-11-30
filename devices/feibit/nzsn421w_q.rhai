// Feibit NZSN421W-Q — Four-Gang Battery-Powered Scene Switch
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "NZSN421W-Q").

device(#{
    zigbee_model: ["FNB56-ZSN21YM1.0"],
    model: "NZSN421W-Q",
    vendor: "Feibit",
    description: "Four-Gang Battery-Powered Scene Switch",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4]] }),
        battery(),
        commands_on_off(#{ endpoint_names: ["1", "2", "3", "4"] }),
    ],
});
