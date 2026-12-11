// easyiot ZB-SP1000 — ZB-SP1000 is an MP3 player that can support 1,000 voices.
// Port of the zigbee-herdsman-converters definition (src/devices/easyiot.ts, "ZB-SP1000").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "ZB-SP1000", manufacturer_name: "easyiot" },
    ],
    model: "ZB-SP1000",
    vendor: "easyiot",
    description: "ZB-SP1000 is an MP3 player that can support 1,000 voices.",

    exposes: [
        e::numeric("play_voice", access::SET).with_description("Please enter ID(1-999)").with_value_min(1).with_value_max(999).with_value_step(1),
        e::numeric("set_volume", access::SET).with_description("Please enter volume(1-30)").with_value_min(1).with_value_max(30).with_value_step(1),
        e::text("last_received_status", access::STATE).with_description("status"),
    ],

    from_zigbee: [local::fz_sp1000_status()],
    to_zigbee: [local::tz_sp1000_play_voice(), local::tz_sp1000_set_volume()],
});
