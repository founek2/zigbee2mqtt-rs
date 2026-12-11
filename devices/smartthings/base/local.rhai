// SmartThings arrival sensors (smartthings.ts)

// fzLocal presence: `presence: true` on each message of `cluster`, false again after
// options.presence_timeout seconds (100 by default) without one
fn fz_presence(cluster, types) {
    extend(#{
        from_zigbee: [#{ cluster: cluster, types: types,
            options: [e::numeric("presence_timeout", access::SET).with_label("Presence timeout")
                .with_description("Time in seconds after which presence is cleared after detecting it (default 100 seconds).")
                .with_value_min(0)],
            convert: |msg, meta| #{ presence: true } }],
        responders: [#{ cluster: cluster, types: types,
            respond: |msg, meta| {
                let timeout = if meta.options.presence_timeout != () { js_number(meta.options.presence_timeout) } else { 100 };
                [zcl::cancel_timers("presence"), zcl::timer("presence", timeout * 1000, zcl::publish_state(#{ presence: false }))]
            } }],
    })
}
