// Sunricher SR-ZGP2801K4-DIM — Pushbutton transmitter module (Green Power)
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts).
import "green_power";

device(#{
    fingerprint: [
        #{ model_id: "GreenPower_2", ieee_addr: "^0x000000005d5.....$" },
        #{ model_id: "GreenPower_2", ieee_addr: "^0x0000000057e.....$" },
        #{ model_id: "GreenPower_2", ieee_addr: "^0x000000001fa.....$" },
        #{ model_id: "GreenPower_2", ieee_addr: "^0x0000000034b.....$" },
        #{ model_id: "GreenPower_2", ieee_addr: "^0x00000000f12.....$" },
        #{ model_id: "GreenPower_2", ieee_addr: "^0x0000000039a.....$" },
        #{ model_id: "GreenPower_2", ieee_addr: "^0x00000000675.....$" },
    ],
    model: "SR-ZGP2801K4-DIM",
    vendor: "Sunricher",
    description: "Pushbutton transmitter module",
    from_zigbee: [green_power::converter(#{ "33": "press_on", "32": "press_off", "55": "press_high",
                                            "56": "press_low", "53": "hold_high", "54": "hold_low",
                                            "52": "release" })],
    exposes: [e::action(["press_on", "press_off", "press_high", "press_low", "hold_high", "hold_low", "release"])],
});
