// EnOcean PTM 215ZE — Pushbutton transmitter module (Green Power)
// Port of the zigbee-herdsman-converters definition (src/devices/enocean.ts, fzLocal.enocean_ptm215ze).
// Button 1: A0 (top left), 2: A1 (bottom left), 3: B0 (top right), 4: B1 (bottom right).

fn action(id) {
    switch id {
        34 => "press_1", 35 => "release_1", 24 => "press_2", 25 => "release_2",
        20 => "press_3", 21 => "release_3", 18 => "press_4", 19 => "release_4",
        100 => "press_1_and_2", 101 => "release_1_and_2", 98 => "press_1_and_3", 99 => "release_1_and_3",
        30 => "press_1_and_4", 31 => "release_1_and_4", 28 => "press_2_and_3", 29 => "release_2_and_3",
        26 => "press_2_and_4", 27 => "release_2_and_4", 22 => "press_3_and_4", 23 => "release_3_and_4",
        16 => "press_energy_bar", 17 => "release_energy_bar", 0 => "press_or_release_all",
        80 => "lock", 81 => "unlock", 82 => "half_open", 83 => "tilt",
    }
}

device(#{
    fingerprint: [#{ model_id: "GreenPower_2", ieee_addr: "^0x00000000015.....$" }],
    model: "PTM 215ZE",
    vendor: "EnOcean",
    description: "Pushbutton transmitter module",
    white_label: [
        #{ vendor: "Easyfit by EnOcean", description: "Wall switch for Zigbee", model: "EWSxZ" },
        #{ vendor: "Trio2sys", description: "Zigbee Green Power complete switch", model: "20020002" },
    ],

    from_zigbee: [#{ cluster: "greenPower", types: ["commandNotification", "commandCommissioningNotification"],
        convert: |msg, meta| {
            let id = msg.data.commandID;
            if already_processed(msg, meta, msg.data.frameCounter, `${meta.device.ieee_address}_${id}`) { return (); }
            if id >= 0xe0 { return (); } // Skip op commands
            let action = action(id);
            if action == () {
                log_error(`PTM 215ZE: missing command '${id}'`);
                return ();
            }
            #{ action: action }
        } }],

    exposes: [
        e::action(["press_1", "release_1", "press_2", "release_2", "press_3", "release_3", "press_4", "release_4",
                   "press_1_and_2", "release_1_and_2", "press_1_and_3", "release_1_and_3", "press_1_and_4",
                   "release_1_and_4", "press_2_and_3", "release_2_and_3", "press_2_and_4", "release_2_and_4",
                   "press_3_and_4", "release_3_and_4", "press_energy_bar", "release_energy_bar",
                   "press_or_release_all", "lock", "unlock", "half_open", "tilt"]),
    ],
});
