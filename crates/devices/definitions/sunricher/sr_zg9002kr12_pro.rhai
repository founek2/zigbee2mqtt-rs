// Sunricher SR-ZG9002KR12-Pro — Zigbee smart wall panel remote
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts).
import "local";

device(#{
    zigbee_model: ["HK-ZRC-K12&RS-E"],
    model: "SR-ZG9002KR12-Pro",
    vendor: "Sunricher",
    description: "Zigbee smart wall panel remote",

    extend: [
        battery(),
        local::srzg9002kr12pro(),
    ],
});
