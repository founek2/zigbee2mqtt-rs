// EnOcean PTM 215Z — Pushbutton transmitter module (Green Power)
// Port of the zigbee-herdsman-converters definition (src/devices/enocean.ts, fzLocal.enocean_ptm215z).
// Button 1: A0 (top left), 2: A1 (bottom left), 3: B0 (top right), 4: B1 (bottom right).

fn action(id) {
    switch id {
        16 => "press_1", 20 => "release_1", 17 => "press_2", 21 => "release_2",
        19 => "press_3", 23 => "release_3", 18 => "press_4", 22 => "release_4",
        100 => "press_1_and_3", 101 => "release_1_and_3", 98 => "press_2_and_4", 99 => "release_2_and_4",
        34 => "press_energy_bar",
        _ => `unknown_${id}`,
    }
}

device(#{
    fingerprint: [
        #{ model_id: "GreenPower_2", ieee_addr: "^0x00000000017.....$" },
        #{ model_id: "GreenPower_2", ieee_addr: "^0x0000000001a4....$" },
    ],
    model: "PTM 215Z",
    vendor: "EnOcean",
    description: "Pushbutton transmitter module",
    white_label: [
        #{ vendor: "Niko", description: "Dimmer switch for Hue system", model: "91004" },
        #{ vendor: "NodOn", description: "Smart switch for Philips Hue", model: "CWS-4-1-01_HUE" },
        #{ vendor: "Vimar", description: "Zigbee Friends of Hue RF switch", model: "03906" },
        #{ vendor: "Sunricher", model: "SR-ZGP2801K4-FOH-E" },
        #{ vendor: "Sunricher", model: "SR-ZG2833PAC" },
        #{ vendor: "LED-Trading", model: "9125" },
        #{ vendor: "Feller", description: "Smart light control for Philips Hue", model: "4120.2.S.FMI.61" },
        #{ vendor: "Namron", description: " Zigbee FOH Green Bryter K4", model: "4512727" },
        #{ vendor: "Senic & Gira", description: "Friends of Hue smart switch", model: "100120" },
    ],

    from_zigbee: [#{ cluster: "greenPower", types: ["commandNotification", "commandCommissioningNotification"],
        convert: |msg, meta| {
            let id = msg.data.commandID;
            if already_processed(msg, meta, msg.data.frameCounter, `${meta.device.ieee_address}_${id}`) { return (); }
            if id >= 0xe0 { return (); } // Skip op commands
            #{ action: action(id) }
        } }],

    exposes: [
        e::action(["press_1", "release_1", "press_2", "release_2", "press_3", "release_3", "press_4", "release_4",
                   "press_1_and_3", "release_1_and_3", "press_2_and_4", "release_2_and_4", "press_energy_bar"]),
    ],
});
