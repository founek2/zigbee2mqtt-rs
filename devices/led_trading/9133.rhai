// LED-Trading 9133 — Pushbutton transmitter module (Green Power)
// Port of the zigbee-herdsman-converters definition (src/devices/led_trading.ts, fzLocal.led_trading_9133).
// An unknown command throws (utils.getFromLookup).

device(#{
    fingerprint: [#{ model_id: "GreenPower_2", ieee_addr: "^0x00000000427.....$" }],
    model: "9133",
    vendor: "LED-Trading",
    description: "Pushbutton transmitter module",

    from_zigbee: [#{ cluster: "greenPower", types: ["commandNotification", "commandCommissioningNotification"],
        convert: |msg, meta| {
            let id = msg.data.commandID;
            if already_processed(msg, meta, msg.data.frameCounter, `${meta.device.ieee_address}_${id}`) { return (); }
            if id >= 0xe0 { return (); } // Skip op commands
            #{ action: get_from_lookup(id, #{ "19": "press_1", "20": "press_2", "21": "press_3", "22": "press_4",
                                              "27": "hold_1", "28": "hold_2", "29": "hold_3", "30": "hold_4" }) }
        } }],

    exposes: [e::action(["press_1", "hold_1", "press_2", "hold_2", "press_3", "hold_3", "press_4", "hold_4"])],
});
