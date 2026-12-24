// Leedarson 6ARCZABZH — 4-Key Remote Controller
// Port of the zigbee-herdsman-converters definition (src/devices/leedarson.ts, "6ARCZABZH").
//
// `CCTSwitch_D0001_levelctrl` / `CCTSwitch_D0001_lighting` keep per endpoint the hold's
// direction and start, the last brightness / colour temperature (for the step's direction)
// and the last command and transaction (button 4 sends a level command, then a colour
// temperature one, published together as `recall`). JavaScript's `undefined` is kept where
// a value isn't stored yet: a comparison with it is false, a duration NaN (published as null),
// a missing direction "undefined".

// `node:assert(key in msg.data)`
fn assert_has(data, key) {
    if !(key in data) {
        throw "The expression evaluated to a falsy value";
    }
}

// `a > b` with `b` possibly undefined
fn greater(a, b) {
    b != () && a > b
}

// `Date.now() - start` with `start` possibly undefined
fn duration(start) {
    if start == () { 0.0 / 0.0 } else { date_now() - start }
}

fn store_key(msg, key) {
    key + "_" + msg.endpoint
}

fn hold(msg, meta, direction) {
    store_put(meta, store_key(msg, "direction"), direction);
    store_put(meta, store_key(msg, "start"), date_now());
}

// the fields of a release (script functions get copies, so they are returned)
fn release(msg, meta, clk) {
    let direction = store_get(meta, store_key(msg, "direction"));
    let duration = duration(store_get(meta, store_key(msg, "start")));
    #{ action: `${clk}_${js_text(direction)}_release`, duration: duration, action_duration: duration }
}

fn fz_levelctrl() {
    #{
        cluster: "genLevelCtrl",
        types: ["commandMoveToLevel", "commandMoveToLevelWithOnOff", "commandMove", "commandStop"],
        convert: |msg, meta| {
            let payload = #{};
            if msg.type == "commandMove" {
                assert_has(msg.data, "movemode");
                let direction = if msg.data.movemode == 1 { "down" } else { "up" };
                payload.action = `brightness_${direction}_hold`;
                hold(msg, meta, direction);
                payload.rate = msg.data.rate;
                payload.action_rate = msg.data.rate;
            } else if msg.type == "commandStop" {
                payload += release(msg, meta, "brightness");
            } else {
                // wrap the messages from button2 and button4 into a single function
                // button2 always sends "commandMoveToLevel"
                // button4 sends two messages, with "commandMoveToLevelWithOnOff" coming first in
                // the sequence, so that's the one we key off of to indicate "button4"; it is
                // published with the second message (the lighting converter below).
                let clk = "brightness";
                let cmd = ();
                assert_has(msg.data, "level");
                payload.action_brightness = msg.data.level;
                payload.action_transition = msg.data.transtime / 10.0;
                payload.brightness = msg.data.level;
                payload.transition = msg.data.transtime / 10.0;
                if msg.type == "commandMoveToLevel" {
                    // pressing the brightness button increments/decrements from 13-254.
                    // when it reaches the end (254) it will start decrementing by a step,
                    // and vice versa.
                    let last = store_get(meta, store_key(msg, "last_brightness"));
                    let direction = if greater(msg.data.level, last) { "up" } else { "down" };
                    cmd = `${clk}_${direction}`;
                    store_put(meta, store_key(msg, "last_brightness"), msg.data.level);
                } else {
                    // This is the 'start' of the 4th button sequence.
                    clk = "memory";
                    store_put(meta, store_key(msg, "last_move_level"), msg.data.level);
                    store_put(meta, store_key(msg, "last_clk"), clk);
                }
                if clk != "memory" {
                    store_put(meta, store_key(msg, "last_seq"), msg.tsn);
                    store_put(meta, store_key(msg, "last_clk"), clk);
                    payload.action = cmd;
                }
            }
            payload
        },
    }
}

fn fz_lighting() {
    #{
        cluster: "lightingColorCtrl",
        types: ["commandMoveToColorTemp", "commandMoveColorTemp"],
        convert: |msg, meta| {
            let payload = #{};
            if msg.type == "commandMoveColorTemp" {
                assert_has(msg.data, "movemode");
                payload.rate = msg.data.rate;
                payload.action_rate = msg.data.rate;
                if msg.data.movemode == 0 {
                    payload += release(msg, meta, "colortemp");
                } else {
                    let direction = if msg.data.movemode == 3 { "down" } else { "up" };
                    payload.action = `colortemp_${direction}_hold`;
                    // store button and start moment
                    hold(msg, meta, direction);
                }
            } else {
                // both button3 and button4 send the command "commandMoveToColorTemp": a
                // command right after "commandMoveToLevelWithOnOff" is button4's second message
                let last_clk = store_get(meta, store_key(msg, "last_clk"));
                let last_seq = store_get(meta, store_key(msg, "last_seq"));
                let seq = msg.tsn;
                let clk = "colortemp";
                assert_has(msg.data, "colortemp");
                payload.color_temp = msg.data.colortemp;
                payload.transition = msg.data.transtime / 10.0;
                payload.action_color_temp = msg.data.colortemp;
                payload.action_transition = msg.data.transtime / 10.0;
                if last_clk == "memory" {
                    payload.action = "recall";
                    payload.brightness = store_get(meta, store_key(msg, "last_move_level"));
                    payload.action_brightness = store_get(meta, store_key(msg, "last_move_level"));
                    // ensure the "last" message was really the message prior to this one
                    // accounts for missed messages (gap >1) and for the remote's rollover from 127 to 0
                    if last_seq != () && ((seq == 0 && last_seq == 127) || seq - last_seq == 1) {
                        clk = ();
                    }
                } else {
                    // pressing the color temp button increments/decrements from 153-370K.
                    // when it reaches the end (370) it will start decrementing by a step,
                    // and vice versa.
                    let last = store_get(meta, store_key(msg, "last_color_temp"));
                    let direction = if greater(msg.data.colortemp, last) { "up" } else { "down" };
                    payload.action = `${clk}_${direction}`;
                    store_put(meta, store_key(msg, "last_color_temp"), msg.data.colortemp);
                }
                if clk != () {
                    store_put(meta, store_key(msg, "last_seq"), seq);
                    store_put(meta, store_key(msg, "last_clk"), clk);
                }
            }
            payload
        },
    }
}

device(#{
    zigbee_model: ["ZBT-CCTSwitch-D0001"],
    model: "6ARCZABZH",
    vendor: "Leedarson",
    description: "4-Key Remote Controller",

    exposes: [
        e::battery(),
        e::action([
            "colortemp_up_release", "colortemp_down_release", "on", "off", "brightness_up",
            "brightness_down", "colortemp_up", "colortemp_down", "colortemp_up_hold",
            "colortemp_down_hold",
        ]),
    ],

    from_zigbee: [fz::command_on(), fz::command_off(), fz_levelctrl(), fz_lighting(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
    ],
});
