// Sunricher SR-ZGP2801K-5C — Pushbutton transmitter module (Green Power)
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, fzLocal.SRZGP2801K45C).
// An unknown command throws (utils.getFromLookup; the keys in herdsman's order, ascending).

device(#{
    fingerprint: [#{ model_id: "GreenPower_2", ieee_addr: "^0x00000000aaf.....$" }],
    model: "SR-ZGP2801K-5C",
    vendor: "Sunricher",
    description: "Pushbutton transmitter module",

    from_zigbee: [#{ cluster: "greenPower", types: ["commandNotification", "commandCommissioningNotification"],
        convert: |msg, meta| {
            let id = msg.data.commandID;
            if already_processed(msg, meta, msg.data.frameCounter, `${meta.device.ieee_address}_${id}`) { return (); }
            if id >= 0xe0 { return (); } // Skip op commands
            #{ action: get_from_lookup(id, [
                ["32", "press_off"], ["33", "press_on"], ["52", "high_low_release"], ["53", "hold_high"],
                ["54", "hold_low"], ["55", "press_high"], ["56", "press_low"], ["64", "rgb_release"],
                ["65", "r_g_b"], ["66", "b_g_r"], ["98", "cw_dec_ww_inc"], ["99", "cw_ww_release"],
                ["100", "ww_inc_cw_dec"],
            ]) }
        } }],

    exposes: [
        e::action(["press_on", "press_off", "press_high", "press_low", "hold_high", "hold_low", "high_low_release",
                   "cw_ww_release", "cw_dec_ww_inc", "ww_inc_cw_dec", "r_g_b", "b_g_r", "rgb_release"]),
    ],
});
