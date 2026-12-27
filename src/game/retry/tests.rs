use super::*;
fn gas() -> Input {
    Input {
        gas: 1.,
        ..Default::default()
    }
}
fn tick(g: &mut Game, input: Input) {
    g.tick(DT, input, Default::default(), Instant::now());
}

// Keep the first jump packet and the next quarter-second of packets out
// of the defender's input queue. Only the final, corrected attack can be
// available as an exercise.
fn encounter(me: usize, block: bool) -> Game {
    let mut g = Game::new(Profile::default(), false);
    let s = Setup {
        mode: Mode::Duel,
        ..Default::default()
    };
    g.go_grid(s, me);
    g.ready();
    g.duel.sync = Sync::new(me);
    g.field.tick = 240;
    for (i, c) in g.field.cars[..2].iter_mut().enumerate() {
        c.set_pose(&g.track, 12. + i as f32 * 9., 0., 62.);
        c.energy = 0.83;
    }
    let mut rival = g.field;
    let mut peer = Sync::new(1 - me);
    for k in 0..346 {
        let v = [
            Input {
                slide: k == 48,
                ..gas()
            },
            Input {
                slide: block && k == 135,
                ..gas()
            },
        ];
        let own = &mut g.duel.sync;
        assert!(own.advance(&mut g.field, &g.track, &s, v[me]));
        assert!(peer.advance(&mut rival, &g.track, &s, v[1 - me]));
        assert!(peer.receive(&own.packet()));
        let msg = peer.packet();
        if !(48..84).contains(&k) && !(130..164).contains(&k) {
            assert!(own.receive(&msg));
        }
        own.reconcile(&mut g.field, &g.track, &s);
        g.retry.receive(own, &g.field);
        own.record_into(&g.field, &mut g.duel.next_sample, &mut g.replay);
    }
    assert!(g.duel.sync.max_rewind >= 28 || me == 0 && !block);
    assert_eq!(
        (g.field.cars[0].act.stomps, g.field.cars[1].act.uppers),
        if block { (0, 1) } else { (1, 0) }
    );
    g.finish(g.field);
    g
}

#[test]
fn practice_can_turn_a_real_spin_into_a_counter_without_changing_the_result() {
    let mut g = encounter(1, false);
    assert_eq!(g.exchange().unwrap().result, Clash::Crushed);
    let official = |g: &Game| {
        (
            g.field.order,
            g.field.tick,
            g.profile.races,
            g.profile.wins,
            g.profile.km,
            scores(g.car()),
            g.duel.score,
            g.duel.sync.head,
            g.duel.sync.sent,
            g.replay.len(),
            g.replay.moments.clone(),
        )
    };
    let before = official(&g);
    g.act(Nav::Moment(true));
    assert!(g.begin_retry());
    let clip = g.retry.clip.as_ref().unwrap();
    let jump = clip.samples.iter().position(|v| v.keys[0].slide).unwrap();
    // Held launch from the playback shortcut must not start an attempt.
    for _ in 0..25 {
        tick(
            &mut g,
            Input {
                slide: true,
                ..Default::default()
            },
        );
    }
    assert_eq!(g.attempt().unwrap().stage, Stage::Ready);
    for block in [false, true, false] {
        tick(&mut g, Default::default());
        for k in 0..475 {
            let jump_now = block && k == ((jump + 86) as f32 / RATE) as usize;
            tick(
                &mut g,
                Input {
                    slide: jump_now,
                    ..gas()
                },
            );
            if g.attempt().unwrap().stage == Stage::Done {
                break;
            }
        }
        let a = g.attempt().unwrap();
        assert_eq!(a.stage, Stage::Done);
        assert_eq!(a.outcome, if block { Clash::Upper } else { Clash::Crushed });
        if block {
            assert!(a.difference > 5.);
        } else {
            assert_eq!(a.difference, 0.);
        }
        assert_eq!(official(&g), before);
        assert_eq!(g.view(16. / 9.).cars[1].act.clash, a.outcome);
    }
    g.act(Nav::Back);
    assert_eq!(g.screen, Screen::Results);
    assert_eq!(official(&g), before);
    assert!(g.attempt().is_none());
    g.act(Nav::Moment(true));
    g.act(Nav::Camera);
    assert!(!g.begin_retry());
}

#[test]
fn corrected_defence_and_held_jump_survive_the_rehearsal() {
    let mut g = encounter(0, true);
    assert_eq!(g.exchange().unwrap().result, Clash::Launched);
    g.act(Nav::Moment(true));
    assert!(g.begin_retry());
    for _ in 0..27 {
        tick(
            &mut g,
            Input {
                slide: true,
                ..Default::default()
            },
        );
    }
    for _ in 0..49 {
        tick(
            &mut g,
            Input {
                slide: true,
                ..gas()
            },
        );
    }
    assert_eq!(g.driving_field().cars[0].act.hops, 0);
    g.focused = false;
    let t = g.driving_field().tick;
    for _ in 0..26 {
        tick(&mut g, gas());
    }
    assert_eq!(g.driving_field().tick, t);
    g.focused = true;
    g.act(Nav::Pause);
    assert_eq!(g.screen, Screen::Results);
    // A discontinuity must only disable practice. The replay is still valid.
    g.retry.clip.as_mut().unwrap().samples.clear();
    g.act(Nav::Moment(true));
    assert!(g.review.is_some() && !g.retry_available());
    tick(&mut g, gas());
    assert!(g.playing);
}

#[test]
fn offline_race_repeats_from_the_same_origin_and_rolls_back_cleanly() {
    let mut g = Game::new(Profile::default(), false);
    let s = Setup {
        laps: 1,
        ..Default::default()
    };
    g.go_grid(s, 0);
    g.ready();
    for _ in 0..20000 {
        let v = g.field.cars[0].pilot(
            &g.track,
            &[],
            0,
            (0.978, g.event.rain(), g.field.time()),
            None,
        );
        tick(&mut g, v);
        if g.screen == Screen::Results {
            break;
        }
    }
    assert_eq!(g.screen, Screen::Results);
    assert!(g.retry.points.len() <= 18 && g.retry.keys.len() <= 240);
    assert!(g.exchange().is_some());
    g.act(Nav::Moment(true));
    assert!(g.retry_available());
    assert!(g.begin_retry());
    let origin = g.driving_field().tick;
    let mut reference = None;
    for _ in 0..3 {
        tick(&mut g, Default::default());
        for k in 0..440 {
            tick(
                &mut g,
                Input {
                    turn: if (66..108).contains(&k) { 1. } else { 0. },
                    slide: k == 52,
                    ..gas()
                },
            );
            if g.attempt().unwrap().stage == Stage::Done {
                break;
            }
        }
        let c = g.driving_field().cars[0];
        let signature = (c.s, c.lane, c.energy, c.act, g.driving_field().tick);
        assert_eq!(reference.get_or_insert(signature), &signature);
    }
    g.act(Nav::Back);
    let mut f = g.field;
    f.tick = origin - 10;
    g.retry.capture(&f, [gas(); 2], 0);
    assert!(g.retry.clip.is_none());
    g.go_grid(s, 0);
    assert!(!g.retry_available() && g.retry.points.is_empty());
}

#[test]
fn practice_camera_and_cues_follow_the_car_in_the_exercise() {
    let mut g = encounter(1, false);
    assert!(!g.battle_cues());
    g.act(Nav::Moment(true));
    assert!(g.battle_cues() && !g.driving_cues());
    assert!(g.begin_retry());
    assert!(g.battle_cues() && g.driving_cues() && !g.live());
    // Keep W down through the change of mode, then release before starting.
    tick(&mut g, gas());
    assert!(g.attempt().unwrap().waiting_release);
    tick(&mut g, Input::default());
    assert!(!g.attempt().unwrap().waiting_release);
    let t0 = g.driving_field().tick;
    let s0 = g.driving_field().cars[1].s;
    tick(&mut g, gas());
    assert_eq!(g.driving_field().tick, t0);
    assert!(g.view(16. / 9.).cars[1].s > s0 + 0.12);
    let me = g.me;
    // Force the two cars to have different throttle and yaw values.
    g.field.cars[me].omega = -1.;
    g.field.cars[me].boost = 0.;
    let car = &mut g.retry.attempt.as_mut().unwrap().field.cars[me];
    car.omega = 0.7;
    car.boost = 1.;
    g.zoom = 0.;
    g.filtered_turn = 0.;
    g.follow_action(0.1, 0.);
    assert!(g.filtered_turn > 0.3 && g.zoom > 0.3);
    g.act(Nav::Pause);
    assert_eq!(g.screen, Screen::Results);
    assert!(!g.battle_cues() && !g.driving_cues());
}
