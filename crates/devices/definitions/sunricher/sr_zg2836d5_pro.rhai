// Sunricher SR-ZG2836D5-Pro — Zigbee smart remote
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts).
import "local";

device(#{
    zigbee_model: ["HK-ZRC-K5&RS-E"],
    model: "SR-ZG2836D5-Pro",
    vendor: "Sunricher",
    description: "Zigbee smart remote",

    extend: [
        battery(),
        local::srzg2836d5pro(),
    ],
});
