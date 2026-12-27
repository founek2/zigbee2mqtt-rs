// Heimgard Technologies HT-SLM-2 — Smart (fingerprint/PIN/RFID) doorlock
// Port of the zigbee-herdsman-converters definition (src/devices/heimgard_technologies.ts, "HT-SLM-2").

device(#{
    zigbee_model: ["HT-SLM-2"],
    model: "HT-SLM-2",
    vendor: "Heimgard Technologies",
    description: "Smart (fingerprint/PIN/RFID) doorlock",
    pin_code_count: 39,
    ota: true,

    exposes: [
        e::lock(),
        e::pincode(),
        e::battery(),
    ],

    from_zigbee: [
        // heimgard.fzLocal.slm_2_lock: fz.lock, and the sound volume as `volume`
        #{ cluster: "closuresDoorLock", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let result = fz::lock().convert(msg, meta);
               if type_of(result) != "map" { result = #{}; }
               if msg.data.soundVolume != () {
                   result.volume = get_from_lookup(msg.data.soundVolume, [["0", "off"], ["1", "low"], ["2", "medium"], ["3", "high"]]);
               }
               result
           } },
        fz::battery(),
        fz::lock_pin_code_response(),
        fz::lock_user_status_response(),
    ],
    to_zigbee: [
        tz::lock(),
        // heimgard.tzLocal.slm_2_sound_volume
        #{ key: ["volume"],
           convert_set: |key, value, meta| [zcl::write("closuresDoorLock", 36, "uint8", get_from_lookup(value, [["off", 0], ["low", 1], ["medium", 2], ["high", 3]]))],
           convert_get: |key, meta| [zcl::read("closuresDoorLock", [36])] },
        tz::identify(),
        tz::pincode_lock(),
        tz::lock_userstatus(),
    ],

    extend: [
        enum_lookup(#{ name: "sound_volume", cluster: "closuresDoorLock", attribute: #{ id: 36, type: 32 }, description: "Sound volume", lookup: [["off", 0], ["low", 1], ["medium", 2], ["high", 3]], access: "ALL" }),
    ],

    configure: [
        zcl::bind("closuresDoorLock", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::lock_state(#{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
        zcl::read("closuresDoorLock", ["lockState", "soundVolume"], #{ endpoint: 1 }),
    ],
});
