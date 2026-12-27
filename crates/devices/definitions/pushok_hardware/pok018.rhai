// PushOk Hardware POK018 — Battery powered loudspeaker
// Port of the zigbee-herdsman-converters definition (src/devices/pushok.ts, "POK018").

const VOLUME_LEVELS = ["3", "6", "9", "12", "15", "18", "21", "24", "27", "30"];
const DEFAULT_VOLUME_INDEX = 7;

// pushokExtend.mp3Play: a track starts with onWithTimedOff (ontime the track, offwaittime the
// index of the volume kept in the state)
fn mp3_play() {
    extend(#{
        exposes: [
            e::numeric("track", access::SET).with_value_min(1).with_value_max(255).with_value_step(1)
                .with_description("Track number to play; writing it starts playback at the current volume"),
            e::enum_("volume", access::SET, global::VOLUME_LEVELS).with_description("Playback volume"),
        ],
        to_zigbee: [#{ key: ["track", "volume"], convert_set: |key, value, meta| {
            if key == "volume" {
                return #{ state: #{ volume: value } };
            }
            let track = math_round(js_number(value));
            if track < 1 { track = 1; }
            if track > 255 { track = 255; }
            let volume_index = global::VOLUME_LEVELS.index_of(js_text(meta.state.volume));
            if volume_index < 0 { volume_index = global::DEFAULT_VOLUME_INDEX; }
            #{
                actions: [zcl::command("genOnOff", "onWithTimedOff", #{ ctrlbits: 0, ontime: track, offwaittime: volume_index }, #{ disable_default_response: true })],
                state: #{ track: track },
            }
        } }],
    })
}

device(#{
    zigbee_model: ["POK018"],
    model: "POK018",
    vendor: "PushOk Hardware",
    description: "Battery powered loudspeaker",
    ota: true,

    extend: [
        enum_lookup(#{ name: "status", lookup: [["unknown", 0], ["idle", 1], ["playing", 2], ["no_tracks", 3], ["no_sd_card", 4], ["no_module", 5]], cluster: "genMultistateInput", attribute: "presentValue", description: "Player status: idle/playing, or a fault. Refreshed only on a play attempt, so it reflects the last check.", access: "STATE_GET", reporting: false }),
        numeric(#{ name: "num_tracks", cluster: "genMultistateValue", attribute: "presentValue", description: "Total tracks on the SD card", access: "STATE_GET", value_min: 0, value_max: 255, value_step: 1, reporting: false }),
        mp3_play(),
        battery(#{ percentage: true, voltage: true, low_status: false, percentage_reporting: false }),
    ],
});
