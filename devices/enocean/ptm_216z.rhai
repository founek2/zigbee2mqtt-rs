// EnOcean PTM 216Z — Pushbutton transmitter module (Green Power)
// Port of the zigbee-herdsman-converters definition (src/devices/enocean.ts, fzLocal.enocean_ptm216z).
// The buttons come as a bit mask in the first payload byte of command 0x69 (press_8bit_vector).
// Button 1: A0 (top left), 2: A1 (bottom left), 3: B0 (top right), 4: B1 (bottom right).

fn action(id) {
    switch id {
        "105_1" => "press_1", "105_2" => "press_2", "105_3" => "press_1_and_2", "105_4" => "press_3",
        "105_5" => "press_1_and_3", "105_6" => "press_2_and_3", "105_7" => "press_1_and_2_and_3",
        "105_8" => "press_4", "105_9" => "press_1_and_4", "105_10" => "press_2_and_4",
        "105_11" => "press_1_and_2_and_4", "105_12" => "press_3_and_4", "105_13" => "press_1_and_3_and_4",
        "105_14" => "press_2_and_3_and_4", "105_15" => "press_all", "105_16" => "press_energy_bar",
        "106_0" => "release", "104_" => "short_press_2_of_2",
    }
}

device(#{
    fingerprint: [#{ model_id: "GreenPower_7", ieee_addr: "^0x00000000015.....$" }],
    model: "PTM 216Z",
    vendor: "EnOcean",
    description: "Pushbutton transmitter module",

    from_zigbee: [#{ cluster: "greenPower", types: ["commandNotification", "commandCommissioningNotification"],
        convert: |msg, meta| {
            let command = msg.data.commandID;
            if already_processed(msg, meta, msg.data.frameCounter, `${meta.device.ieee_address}_${command}`) { return (); }
            if command >= 0xe0 { return (); } // Skip op commands
            // `${commandID}_${"raw" in commandFrame ? (raw[0] ?? "") : ""}`
            let raw = msg.data.commandFrame.raw;
            let first = if type_of(raw) == "array" && raw.len() > 0 { raw[0] } else { "" };
            let id = `${command}_${first}`;
            let action = action(id);
            if action == () {
                log_error(`PTM 216Z: missing command '${id}'`);
                return ();
            }
            #{ action: action }
        } }],

    exposes: [
        e::action(["press_1", "press_2", "press_1_and_2", "press_3", "press_1_and_3", "press_2_and_3",
                   "press_1_and_2_and_3", "press_4", "press_1_and_4", "press_2_and_4", "press_1_and_2_and_4",
                   "press_3_and_4", "press_1_and_3_and_4", "press_2_and_3_and_4", "press_all",
                   "press_energy_bar", "release", "short_press_2_of_2"]),
    ],
});
