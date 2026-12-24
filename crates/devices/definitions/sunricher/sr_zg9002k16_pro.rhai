// Sunricher SR-ZG9002K16-Pro — Zigbee smart wall panel remote
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts).
import "local";

device(#{
    zigbee_model: ["HK-ZRC-K16N-E"],
    model: "SR-ZG9002K16-Pro",
    vendor: "Sunricher",
    description: "Zigbee smart wall panel remote",

    extend: [
        battery(),
        local::srzg9002k16pro(),
    ],
});
