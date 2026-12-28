// Shelly SBHT-103C — BLU H&T display Zigbee
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).

import "local";

device(#{
    fingerprint: [#{ model_id: "BLU H&T Display ZB", manufacturer_name: "Shelly" }],
    model: "SBHT-103C",
    vendor: "Shelly",
    description: "BLU H&T display Zigbee",
    extend: [battery(), temperature(), humidity()] + local::shelly_light_level() + [identify(#{ is_sleepy: true })],
});
