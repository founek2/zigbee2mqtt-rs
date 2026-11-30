// Tuya TS0601_cover_3 — Cover motor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_cover_3").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_68nvbio9" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_pw7mji0l" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_cf1sl3tj" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_nw1r9hp6" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_9p5xmj5r" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_eevqq1uv" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ejh6owwz" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ba69l9ol" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_68nvbi09" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_vexa5o82" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_sfqyhvpv" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_n73badib" },
    ],
    model: "TS0601_cover_3",
    vendor: "Tuya",
    description: "Cover motor",
    white_label: [
        #{ vendor: "Zemismart", model: "ZM16EL-03/33", description: "Cover motor", fingerprint: [#{ manufacturer_name: "_TZE200_68nvbio9" }, #{ manufacturer_name: "_TZE200_68nvbi09" }] },
        #{ vendor: "Zemismart", model: "ZM25EL", description: "Cover motor", fingerprint: [#{ manufacturer_name: "_TZE200_pw7mji0l" }] },
        #{ vendor: "Zemismart", model: "ZM85EL-2Z", description: "Roman Rod I type U curtains track", fingerprint: [#{ manufacturer_name: "_TZE200_cf1sl3tj" }, #{ manufacturer_name: "_TZE200_nw1r9hp6" }] },
        #{ vendor: "Hiladuo", model: "B09M3R35GC", description: "Motorized roller shade", fingerprint: [#{ manufacturer_name: "_TZE200_9p5xmj5r" }] },
        #{ vendor: "Tuya", model: "MYQ-RM25-1.3/25-BZ", description: "Tubular roller blind motor", fingerprint: [#{ manufacturer_name: "_TZE200_vexa5o82" }] },
        #{ vendor: "Shaman", model: "25EB-1/30-TYZ", description: "Motorized roller shade", fingerprint: [#{ manufacturer_name: "_TZE200_sfqyhvpv" }] },
        #{ vendor: "Nova Digital", model: "ZBCMR-02", description: "Roller Blind Motor", fingerprint: [#{ manufacturer_name: "_TZE284_n73badib" }] },
    ],

    options: [
        e::binary("invert_cover", access::SET, true, false).with_description("Inverts the reported cover position and the state derived from it, false: open=100,close=0, true: open=0,close=100 (default false)."),
    ],

    exposes: [
        e::battery(),
        e::cover().with_position().set_access("position", access::STATE_SET),
        e::enum_("reverse_direction", access::STATE_SET, ["forward", "back"]).with_description("Reverse the motor direction"),
        e::enum_("cover_limit", access::STATE_SET, ["set_up", "set_down", "delete_up", "delete_down", "delete_both"]).with_description("Set current position as the limit position").with_category("config"),
        e::enum_("click_control", access::STATE_SET, ["up", "down"]).with_description("Step control"),
        e::binary("motor_fault", access::STATE, true, false),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "coverAction"],
            [2, "position", "coverPosition"],
            [3, "position", "coverPosition"],
            [5, "reverse_direction", #{ lookup: #{ "forward": tuya::enum_(0), "back": tuya::enum_(1) } }],
            [12, "motor_fault", "trueFalse1"],
            [13, "battery", "raw"],
            [16, "cover_limit", "coverLimit"],
            [20, "click_control", "clickControl"],
        ]),
    ],
});
