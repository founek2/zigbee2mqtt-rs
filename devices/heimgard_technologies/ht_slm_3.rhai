// Heimgard Technologies HT-SLM-3 — Entry (PIN/RFID) door lock
// Port of the zigbee-herdsman-converters definition (src/devices/heimgard_technologies.ts, "HT-SLM-3").

device(#{
    zigbee_model: ["HT-SLM-3"],
    model: "HT-SLM-3",
    vendor: "Heimgard Technologies",
    description: "Entry (PIN/RFID) door lock",
    pin_code_count: 39,
    ota: true,

    exposes: [
        e::lock(),
        e::pincode(),
        e::battery(),
        e::sound_volume(),
    ],

    from_zigbee: [fz::lock(), fz::battery(), fz::lock_pin_code_response(), fz::lock_user_status_response()],
    to_zigbee: [tz::lock(), tz::lock_sound_volume(), tz::identify(), tz::pincode_lock(), tz::lock_userstatus()],

    configure: [
        zcl::bind("closuresDoorLock", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("closuresDoorLock", "lockState", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::read("closuresDoorLock", ["lockState", "soundVolume"], #{ endpoint: 1 }),
    ],
});
