// Tuya TS0601_dimmer_1_gang_1 — 1 gang smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_dimmer_1_gang_1").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ip2akl4w" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_1agwnems" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_la2c2uo9" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_579lguh2" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_vucankjx" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_4mh6tyyo" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_hlx9tnzb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_n9ctkb6j" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_9qhuzgo0" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_9cxuhakf" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_a0syesf5" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_3p5ydos3" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_swaamsoy" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ojzhk75b" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_w4cryh2i" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_dfxkcots" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_68utemio" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_9i9dt8is" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ctq0k47x" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ebwgzdqq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_vevc4c6g" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_0nauxa0p" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ykgar0ow" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_m1cvyneb" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_0hb4rdnp" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_gne0e6mk" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_68utemio" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_itp8dt7f" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE28C1000000_68utemio" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_xc7dve2g" },
    ],
    model: "TS0601_dimmer_1_gang_1",
    vendor: "Tuya",
    description: "1 gang smart dimmer",
    white_label: [
        #{ vendor: "Lerlink", model: "X706U" },
        #{ vendor: "Moes", model: "ZS-EUD_1gang" },
        #{ vendor: "Larkkey", model: "ZSTY-SM-1DMZG-EU" },
        #{ vendor: "Earda", model: "EDM-1ZAA-EU" },
        #{ vendor: "Earda", model: "EDM-1ZAB-EU" },
        #{ vendor: "Earda", model: "EDM-1ZBA-EU" },
        #{ vendor: "Mercator Ikuü", model: "SSWD01" },
        #{ vendor: "Moes", model: "ZS-USD" },
        #{ vendor: "Moes", model: "EDM-1ZBB-EU" },
        #{ vendor: "Moes", model: "ZS-SR-EUD-1", description: "Star ring smart dimmer switch 1 gang", fingerprint: [#{ manufacturer_name: "_TZE204_hlx9tnzb" }] },
        #{ vendor: "Moes", model: "MS-105Z", description: "Smart Dimmer module", fingerprint: [#{ manufacturer_name: "_TZE200_la2c2uo9" }] },
        #{ vendor: "Mercator Ikuü", model: "SSWM-DIMZ", description: "Switch Mechanism", fingerprint: [#{ manufacturer_name: "_TZE200_9cxuhakf" }] },
        #{ vendor: "Zemismart", model: "ZN2S-US1-SD", description: "Single gang dimmer", fingerprint: [#{ manufacturer_name: "_TZE204_68utemio" }, #{ manufacturer_name: "_TZE284_68utemio" }] },
        #{ vendor: "Mercator Ikuü", model: "SSWRM-ZB", description: "Rotary dimmer mechanism", fingerprint: [#{ manufacturer_name: "_TZE200_a0syesf5" }] },
        #{ vendor: "Lonsonho", model: "EDM-1ZBB-EU", description: "Smart Dimmer Switch", fingerprint: [#{ manufacturer_name: "_TZE200_0nauxa0p" }] },
        #{ vendor: "ION Industries", model: "ID200W-ZIGB", description: "LED Zigbee Dimmer", fingerprint: [#{ manufacturer_name: "_TZE200_ykgar0ow" }, #{ manufacturer_name: "_TZE200_4mh6tyyo" }, #{ manufacturer_name: "_TZE200_itp8dt7f" }] },
        #{ vendor: "ION Industries", model: "90.500.090", description: "Zigbee Dimmer Master/Slave set", fingerprint: [#{ manufacturer_name: "_TZE200_0hb4rdnp" }] },
        #{ vendor: "ION Industries", model: "90.500.040", description: "LED Zigbee Dimmer", fingerprint: [#{ manufacturer_name: "_TZE200_gne0e6mk" }] },
    ],

    exposes: |device, options| {
        let exposes = [
            e::light().with_brightness().with_min_brightness().with_max_brightness().set_access("state", access::STATE_SET).set_access("brightness", access::STATE_SET).set_access("min_brightness", access::STATE_SET).set_access("max_brightness", access::STATE_SET),
            e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1),
            e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        ];
        if is_dummy_device(device) || device.manufacturer_name in ["_TZE200_0nauxa0p", "_TZE200_1agwnems", "_TZE200_3p5ydos3", "_TZE200_579lguh2", "_TZE200_9cxuhakf", "_TZE200_9i9dt8is", "_TZE200_a0syesf5", "_TZE200_ctq0k47x", "_TZE200_dfxkcots", "_TZE200_ebwgzdqq", "_TZE200_ip2akl4w", "_TZE200_la2c2uo9", "_TZE200_ojzhk75b", "_TZE200_swaamsoy", "_TZE200_vucankjx", "_TZE200_w4cryh2i", "_TZE204_68utemio", "_TZE204_9qhuzgo0", "_TZE204_hlx9tnzb", "_TZE204_n9ctkb6j", "_TZE204_vevc4c6g", "_TZE284_68utemio", "_TZE284_m1cvyneb", "_TZE284_xc7dve2g", "_TZE28C1000000_68utemio"] {
            exposes += [
                e::enum_("light_type", access::STATE_SET, ["led", "incandescent", "halogen"]).with_description("Type of light attached to the device"),
                e::enum_("backlight_mode", access::STATE_SET, ["off", "normal", "inverted"]).with_description("Mode of the backlight").with_category("config"),
            ];
        }
        exposes
    },

    from_zigbee: [fz::on_off(), fz::brightness()],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "onOff", #{ skip: "state_on_and_brightness_present" }],
            [2, "brightness", "scale0_254to0_1000"],
            [3, "min_brightness", "scale0_254to0_1000"],
            [4, "light_type", "lightType"],
            [5, "max_brightness", "scale0_254to0_1000"],
            [6, "countdown", "countdown"],
            [14, "power_on_behavior", "powerOnBehavior"],
            [21, "backlight_mode", "backlightModeOffNormalInverted"],
        ]),
    ],

    configure: [
        zcl::if_device(#{ manufacturer_name: ["_TZE200_ykgar0ow", "_TZE200_4mh6tyyo"] }, [
            zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
            zcl::bind("genOnOff", #{ endpoint: 1 }),
            zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
            zcl::report("genOnOff", "onOff", 0, 0, 0, #{ endpoint: 1 }),
            zcl::report("genLevelCtrl", "currentLevel", 1, 0, 1, #{ endpoint: 1 }),
        ], []),
    ],
});
