# The network

What happens between the stick and the devices, whatever protocol the host speaks to the stick.

Source: [Zigbee Specification](https://csa-iot.org/wp-content/uploads/2023/04/05-3474-23-csg-zigbee-specification-compressed.pdf)
(05-3474-23). Code: `src/mesh/`.

## Addresses

The coordinator is 0x0000. A device has its IEEE address for life, and a network address from the coordinator
that changes when it rejoins. The simulator hands out 0x1111 steps, so addresses are easy to tell apart in a log.

| Broadcast address | Reaches |
|---|---|
| 0xFFFC | routers |
| 0xFFFD | every device that always listens |
| 0xFFFF and the other reserved ones | every device |

A group frame reaches the endpoints that are in the group, on devices that always listen.

## Sending to a device

| The device | The host hears |
|---|---|
| listens | the frame was acknowledged, after 2 ms |
| has no power, or a router on the way has none | no acknowledgement |
| isn't in the network | no acknowledgement |
| sleeps | nothing yet (see below) |

An acknowledgement says the frame arrived, not that the device did what it asks for. The device's answer follows
after `SimConfig::reply_delay`. Broadcasts and group frames are always reported as sent.

## Sleeping devices

A battery device switches its receiver off. Its parent keeps frames for it, and the device asks for them
("polls") now and then.

* The parent keeps a frame for 7.68 s. Then the host hears that it expired.
* A device polls at its `long_poll` interval, if it has one, and whenever it sends something. After sending it
  listens for another 500 ms.
* A Poll Control check-in keeps it awake longer: see [devices.md](devices.md).

Being a battery device isn't enough to sleep in a test: it listens until `Simulator::sleep`, so a test that
doesn't care about sleeping needn't wait. `wake` makes it listen again.

## Joining

1. The host opens the coordinator, one router, or all of them, for a number of seconds.
2. After `SimConfig::join_delay` a device in pairing mode looks for something open: the router given with
   `SimDevice::behind`, or else the coordinator or any open router.
3. The trust center lets it in if the host's policy allows joins and the key fits: the well-known
   `ZigBeeAlliance09`, or the key of its install code.
4. The host hears of the join, and 30 ms later the device's announce (Device_annce, to 0xFFFD).

The key of an install code is its AES-MMO hash (Zigbee Specification, B.6), over the code with its CRC-16/X-25.

`rejoin` gives a device a new network address; its bindings, groups and reporting stay. `power_off` and
`power_on` keep the address, and the device announces itself. A device that leaves
forgets its bindings, groups, scenes and reporting; it can be paired again.

## Tables

Routers and the coordinator answer Mgmt_Lqi (3 neighbors per answer) and Mgmt_Rtg (10 routes), built from who hangs
on whom: the parent, the children, and for the coordinator the routers next to it as siblings. End devices
answer "not supported".

A Mgmt_NWK_Update to the coordinator scans the energy on the channels (always the same made-up values), or
moves the network to another channel. Every device follows.

## Things that go wrong

`Simulator::inject` takes a `Fault` for a device, narrowed to a cluster or command if needed. It hits the next
matching frame, or as many as `times`, `after` and `always` say.

| `Fault` | Effect |
|---|---|
| `Lost` | no acknowledgement; the device never sees the frame |
| `NoAnswer` | the device acts on the frame, its answer is lost |
| `Delay` | the answer comes later |
| `Status` | the device refuses with this ZCL or ZDO status |
| `Busy` | the stick refuses to send |

Only `Lost` applies to broadcasts and group frames.

`Simulator::fail` takes an `NcpFault`, which hits the coordinator itself. The first three are the EmberZNet
NCP's, on its serial line ([ash.md](ash.md#when-the-ncp-fails)), `SlowAnswer` Z-Stack's:

| `NcpFault` | Effect |
|---|---|
| `Reset(code)` | the NCP reboots on its own: an RSTACK with `code`, then nothing until the host's RST |
| `Error(code)` | an ERROR frame with `code`, then nothing until the host's RST |
| `Hang` | the port stays open, the NCP sends nothing anymore |
| `SlowAnswer { subsystem, id, delay }` | Z-Stack answers this MT command `delay` late, from now on (`startupFromApp` and `bdbStartCommissioning` answer once the stack has started) |
