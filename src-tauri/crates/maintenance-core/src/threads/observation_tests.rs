use super::{
    consistency,
    history::{self, HistoryLimits},
    observation::*,
    repair,
};
use std::{collections::BTreeSet, fs};

#[test]
fn history_replay_matches_independent_limits_plain_and_zstd() {
    let t = tempfile::tempdir().unwrap();
    let samples: Vec<Vec<u8>> = vec![
        vec![], b"{}\n".to_vec(), b"{}".to_vec(), b"\n\r\n \n{bad}\n\xff\n".to_vec(),
        b"{\"ordinal\":4}\n{\"ordinal\":4}\n{\"ordinal\":2}\n{broken".to_vec(),
        b"{\"ordinal\":4,\"type\":\"session_meta\",\"payload\":{\"history_base\":{\"thread_id\":\"missing\",\"end_ordinal_exclusive\":4}}}\n{\"ordinal\":5,\"type\":\"session_meta\",\"payload\":{\"history_base\":{}}}\n".to_vec(),
        [vec![b'x'; 600], b"\n{\"ordinal\":1}\n{\"ordinal\":1}\n".to_vec()].concat(),
    ];
    for (i, bytes) in samples.iter().enumerate() {
        for compressed in [false, true] {
            let p = t
                .path()
                .join(format!("{i}.jsonl{}", if compressed { ".zst" } else { "" }));
            fs::write(
                &p,
                if compressed {
                    zstd::stream::encode_all(bytes.as_slice(), 1).unwrap()
                } else {
                    bytes.clone()
                },
            )
            .unwrap();
            for budget in [
                0,
                1,
                2,
                3,
                10,
                bytes.len() as u64,
                bytes.len() as u64 + 1,
                4096,
            ] {
                for line_bytes in [1, 8, 512, 0x1800001] {
                    for drain_bytes in [0, 10, 4096] {
                        let limits = HistoryLimits {
                            line_bytes,
                            drain_bytes,
                            ..Default::default()
                        };
                        let expected =
                            history::scan_history_file(&p, &BTreeSet::new(), budget, limits);
                        let actual = with_scope(|| {
                            history::scan_history_file(&p, &BTreeSet::new(), budget, limits)
                        });
                        assert_eq!(actual, expected, "sample={i} compressed={compressed} budget={budget} line={line_bytes} drain={drain_bytes}");
                    }
                }
            }
        }
    }
}
#[test]
fn consumers_share_one_open_and_decode_with_first_last_settings_rules() {
    let t = tempfile::tempdir().unwrap();
    for compressed in [false, true] {
        let p = t.path().join(format!(
            "shared.jsonl{}",
            if compressed { ".zst" } else { "" }
        ));
        let bytes = b"{\"type\":\"session_meta\",\"payload\":{\"id\":\"a\",\"model_provider\":\"external\",\"base_instructions\":{\"text\":\"healthy\"}}}\r\n{\"type\":\"event_msg\",\"payload\":{\"type\":\"thread_settings_applied\",\"thread_settings\":{\"model_provider_id\":\"old\"}}}\n{\"type\":\"session_meta\",\"payload\":{\"id\":\"a\",\"model_provider\":\"openai\"}}\n{\"type\":\"event_msg\",\"payload\":{\"type\":\"thread_settings_applied\",\"thread_settings\":{\"model_provider_id\":\"latest\"}}}\n{\"type\":\"response_item\",\"payload\":{\"type\":\"custom_tool_call\",\"id\":\"ct_abc\"}}";
        fs::write(
            &p,
            if compressed {
                zstd::stream::encode_all(&bytes[..], 1).unwrap()
            } else {
                bytes.to_vec()
            },
        )
        .unwrap();
        let expected = consistency::read_rollout_provider_anchors(&p).unwrap();
        let expected_ids = repair::count_invalid_response_item_ids(&p).unwrap();
        with_scope(|| {
            assert_eq!(
                consistency::read_rollout_provider_anchors(&p).unwrap(),
                expected
            );
            assert_eq!(
                repair::count_invalid_response_item_ids(&p).unwrap(),
                expected_ids
            );
            history::scan_history_file(&p, &BTreeSet::new(), 4096, Default::default());
            assert_eq!(metrics(), (1, bytes.len() as u64));
            validate().unwrap();
        });
        assert!(!active());
    }
}
#[test]
fn cache_rejects_replacement_and_new_round_reads_changes() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("a.jsonl");
    fs::write(&p, b"{}\n").unwrap();
    with_scope(|| {
        read(&p).unwrap().unwrap();
        let replacement = t.path().join("new");
        fs::write(&replacement, b"[]\n").unwrap();
        fs::rename(replacement, &p).unwrap();
        assert!(validate().is_err());
        assert!(read(&p).unwrap().is_err());
    });
    with_scope(|| {
        assert_eq!(read(&p).unwrap().unwrap().bytes_read, 3);
        assert_eq!(metrics().0, 1);
        validate().unwrap();
    });
}
#[test]
fn plain_preference_change_invalidates_and_hardlinks_deduplicate() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("a.jsonl");
    let z = p.with_extension("jsonl.zst");
    fs::write(&z, zstd::stream::encode_all(&b"{}\n"[..], 1).unwrap()).unwrap();
    with_scope(|| {
        read(&z).unwrap().unwrap();
        fs::write(&p, b"{}\n").unwrap();
        assert!(validate().is_err());
    });
    let alias = t.path().join("alias.jsonl");
    fs::hard_link(&p, &alias).unwrap();
    with_scope(|| {
        read(&p).unwrap().unwrap();
        read(&alias).unwrap().unwrap();
        assert_eq!(metrics().0, 1);
        validate().unwrap();
    });
}
#[test]
fn mid_stream_changes_and_oversized_records_never_prove_healthy() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("a.jsonl");
    fs::write(&p, b"{}\n{}\n").unwrap();
    let changed = p.clone();
    super::observation::after_record(move || fs::write(changed, b"[]\n[]\n").unwrap());
    with_scope(|| {
        assert!(read(&p).unwrap().is_err());
    });
    let mut data = vec![b'x'; 0x1800002];
    data.extend_from_slice(b"\n{bad}\n");
    fs::write(&p, &data).unwrap();
    let expected =
        history::scan_history_file(&p, &BTreeSet::new(), 64 * 1024 * 1024, Default::default());
    with_scope(|| {
        let actual =
            history::scan_history_file(&p, &BTreeSet::new(), 64 * 1024 * 1024, Default::default());
        assert_eq!(actual, expected);
        assert!(read(&p).unwrap().unwrap().require_complete().is_err());
    });
}

#[test]
fn history_summary_exhaustion_does_not_discard_complete_provider_evidence() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("dense.jsonl");
    let mut bytes = b"{\"type\":\"session_meta\",\"payload\":{\"id\":\"dense\",\"model_provider\":\"openai\"}}\n".to_vec();
    bytes.extend(b"{}\n".repeat(30_000));
    bytes.extend_from_slice(b"{\"type\":\"event_msg\",\"payload\":{\"type\":\"thread_settings_applied\",\"thread_settings\":{\"model_provider_id\":\"aimai1\"}}}\n");
    fs::write(&p, bytes).unwrap();
    let observed = super::observation::scan(&p, 4 * 1024 * 1024, 2 * 1024 * 1024).unwrap();
    assert!(
        observed.require_complete().is_ok(),
        "history summary limit must not truncate provider stream"
    );
    assert_eq!(
        observed
            .anchors
            .as_ref()
            .unwrap()
            .as_ref()
            .unwrap()
            .native
            .as_deref(),
        Some("aimai1")
    );
    let h = observed.history(&BTreeSet::new(), 4 * 1024 * 1024, Default::default());
    assert!(!h.complete);
    assert!(h.error.as_deref().is_some_and(|e| e.contains("summary")));
}

#[test]
fn large_plain_history_uses_native_reverse_tail_and_preserves_latest_settings() {
    use std::io::{Seek, SeekFrom, Write};
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("large.jsonl");
    let first = b"{\"type\":\"session_meta\",\"payload\":{\"id\":\"large\",\"model_provider\":\"openai\"}}\n";
    let mut file = fs::File::create(&p).unwrap();
    file.write_all(first).unwrap();
    file.seek(SeekFrom::Start(65 * 1024 * 1024)).unwrap();
    file.write_all(b"\n").unwrap();
    file.write_all(first).unwrap();
    file.write_all(b"{\"type\":\"event_msg\",\"payload\":{\"type\":\"thread_settings_applied\",\"thread_settings\":{\"model_provider_id\":\"aimai1\"}}}\n").unwrap();
    drop(file);
    let expected = consistency::read_rollout_provider_anchors(&p).unwrap();
    with_scope(|| {
        let observed = read(&p).unwrap().unwrap();
        assert!(observed.require_complete().is_err());
        assert_eq!(
            consistency::read_rollout_provider_anchors(&p).unwrap(),
            expected
        );
        assert_eq!(
            consistency::read_rollout_provider_anchors(&p)
                .unwrap()
                .unwrap()
                .native
                .as_deref(),
            Some("aimai1")
        );
        validate().unwrap();
    });
}

#[test]
fn native_fallback_keeps_invalid_settings_and_source_change_errors() {
    let t = tempfile::tempdir().unwrap();
    for compressed in [false, true] {
        let p = t.path().join(format!(
            "fallback-{compressed}.jsonl{}",
            if compressed { ".zst" } else { "" }
        ));
        let mut bytes = b"{\"type\":\"session_meta\",\"payload\":{\"id\":\"a\",\"model_provider\":\"openai\"}}\n".to_vec();
        bytes.extend_from_slice(b"{\"type\":\"event_msg\",\"payload\":{\"type\":\"thread_settings_applied\",\"thread_settings\":{}}}\n");
        fs::write(
            &p,
            if compressed {
                zstd::stream::encode_all(bytes.as_slice(), 1).unwrap()
            } else {
                bytes.clone()
            },
        )
        .unwrap();
        with_scope(|| {
            // Force the general observation to be incomplete without changing the file.
            super::observation::force_partial(&p);
            let result = consistency::read_rollout_provider_anchors(&p);
            assert!(format!("{:?}", result.unwrap_err()).contains("settings has no provider"));
            fs::write(&p, b"changed\n").unwrap();
            assert!(consistency::read_rollout_provider_anchors(&p).is_err());
            assert!(validate().is_err());
        });
    }
}

#[test]
fn provider_budget_exhaustion_falls_back_to_unbounded_native_read() {
    use std::{cell::RefCell, rc::Rc};
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("big.jsonl");
    fs::write(&p, b"{}\n").unwrap();
    with_scope(|| {
        let calls: Rc<RefCell<Vec<Option<u64>>>> = Rc::new(RefCell::new(vec![]));
        let observed = {
            let calls = calls.clone();
            super::observation::native_provider(&p, move |budget| {
                calls.borrow_mut().push(budget);
                match budget {
                    Some(_) => Err(consistency::RolloutReadFailure::Other(
                        "native provider reverse-tail budget exhausted; not verified".into(),
                    )),
                    None => Ok(Some(consistency::RolloutProviderAnchors {
                        first: Some("openai".into()),
                        last: None,
                        native: None,
                    })),
                }
            })
            .unwrap()
            .unwrap()
        };
        assert_eq!(observed.first.as_deref(), Some("openai"));
        assert_eq!(calls.borrow().len(), 2);
        assert!(calls.borrow()[0].is_some());
        assert!(calls.borrow()[1].is_none());
        // The unbounded answer is cached; a later call must not re-read.
        super::observation::native_provider(&p, |_| {
            Err(consistency::RolloutReadFailure::Other(
                "must not re-read".into(),
            ))
        })
        .unwrap()
        .unwrap();
        assert_eq!(calls.borrow().len(), 2);
        validate().unwrap();
    });
}

#[test]
fn incomplete_and_summary_budget_never_prove_healthy() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("a.jsonl");
    fs::write(&p, b"{}\n{}\n").unwrap();
    let observed = super::observation::scan(&p, 4, 1024 * 1024 * 4).unwrap();
    assert!(observed.require_complete().is_err());
    assert!(super::observation::scan(&p, 64, 0).is_err());
}
fn append(path: &std::path::Path, bytes: &[u8]) {
    use std::io::Write;
    fs::OpenOptions::new()
        .append(true)
        .open(path)
        .unwrap()
        .write_all(bytes)
        .unwrap();
}
#[test]
fn live_appends_accept_growth_but_strict_scope_does_not() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("a.jsonl");
    fs::write(&p, b"{\"ordinal\":1}\n").unwrap();
    with_scope(|| {
        read(&p).unwrap().unwrap();
        append(&p, b"{\"ordinal\":2}\n");
        assert!(validate().is_err());
    });
    with_scope(|| {
        tolerate_live_appends();
        let first = read(&p).unwrap().unwrap();
        append(&p, b"{\"ordinal\":3}\n");
        validate().unwrap();
        // Later consumers see the same stable observation, not the appended record.
        assert_eq!(read(&p).unwrap().unwrap().bytes_read, first.bytes_read);
        validate().unwrap();
    });
}
#[test]
fn live_appends_during_stream_read_only_the_stamped_prefix() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("a.jsonl");
    let body = b"{\"ordinal\":1}\n{\"ordinal\":2}\n";
    fs::write(&p, body).unwrap();
    let grow = p.clone();
    super::observation::after_record(move || append(&grow, b"{\"ordinal\":3}\n{\"partial\":"));
    with_scope(|| {
        tolerate_live_appends();
        let observed = read(&p).unwrap().unwrap();
        assert_eq!(observed.bytes_read, body.len() as u64);
        validate().unwrap();
    });
}
#[test]
fn live_appends_reject_in_place_rewrite_and_truncation() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("a.jsonl");
    fs::write(&p, b"{\"ordinal\":1}\n").unwrap();
    with_scope(|| {
        tolerate_live_appends();
        read(&p).unwrap().unwrap();
        // Same inode, longer: metadata looks like an append, but observed bytes changed.
        fs::OpenOptions::new()
            .write(true)
            .open(&p)
            .and_then(|mut f| std::io::Write::write_all(&mut f, b"{\"ordinal\":9}\n{\"x\":1}\n"))
            .unwrap();
        assert!(validate().is_err());
    });
    fs::write(&p, b"{\"ordinal\":1}\n{\"ordinal\":2}\n").unwrap();
    with_scope(|| {
        tolerate_live_appends();
        read(&p).unwrap().unwrap();
        fs::OpenOptions::new().write(true).open(&p).unwrap().set_len(3).unwrap();
        assert!(validate().is_err());
    });
}
#[test]
fn live_appends_never_cover_compressed_rollouts() {
    let t = tempfile::tempdir().unwrap();
    let z = t.path().join("a.jsonl.zst");
    fs::write(&z, zstd::stream::encode_all(&b"{}\n"[..], 1).unwrap()).unwrap();
    with_scope(|| {
        tolerate_live_appends();
        read(&z).unwrap().unwrap();
        append(&z, &zstd::stream::encode_all(&b"{}\n"[..], 1).unwrap());
        assert!(validate().is_err());
    });
}

#[cfg(unix)]
#[test]
fn repair_ticket_reuses_complete_summaries_and_reopens_rewritten_plain_and_zstd() {
    use std::fs::{File, FileTimes};
    for compressed in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let roots = [dir.path().to_path_buf()];
        let path = dir.path().join(if compressed {
            "rollout-a.jsonl.zst"
        } else {
            "rollout-a.jsonl"
        });
        let bytes = |id: &str| {
            let raw = format!("{{\"type\":\"session_meta\",\"payload\":{{\"id\":\"{id}\",\"model_provider\":\"openai\"}}}}\r\n{{}}\n");
            if compressed {
                zstd::stream::encode_all(raw.as_bytes(), 1).unwrap()
            } else {
                raw.into_bytes()
            }
        };
        let inspect = |id: &str, opens| {
            with_full_scope(&roots, 1024, || {
                let o = read(&path).unwrap().unwrap();
                assert_eq!(o.first_meta.as_ref().unwrap()["payload"]["id"], id);
                assert_eq!(metrics(), (opens, o.bytes_read));
                assert_eq!(o.positions, [Some(0), Some(0), None]);
                validate().unwrap();
            })
            .unwrap()
        };
        let mut ticket = RepairHistory::default();
        fs::write(&path, bytes("1")).unwrap();
        ticket.run(|| inspect("1", 1));
        assert!(prepared(&path).is_none());
        ticket.run(|| {
            inspect("1", 0);
            with_full_scope(&roots, 1024, || {
                read(&path).unwrap().unwrap();
                let before = fs::metadata(&path).unwrap();
                let after = bytes("2");
                assert_eq!(before.len(), after.len() as u64);
                fs::write(&path, after).unwrap();
                File::options()
                    .write(true)
                    .open(&path)
                    .unwrap()
                    .set_times(FileTimes::new().set_modified(before.modified().unwrap()))
                    .unwrap();
                assert_eq!(
                    before.modified().unwrap(),
                    fs::metadata(&path).unwrap().modified().unwrap()
                );
                assert!(validate().unwrap_err().contains("changed"));
                assert!(prepared(&path).is_none());
            })
            .unwrap();
            inspect("2", 1);
            inspect("2", 0);
            let replacement = dir.path().join("replacement");
            fs::write(&replacement, bytes("3")).unwrap();
            fs::rename(replacement, &path).unwrap();
            inspect("3", 1);
            // A summary must never turn a partial new observation into a complete one.
            with_full_scope(&roots, 2, || {
                assert!(!read(&path).unwrap().unwrap().complete);
                assert_eq!(metrics(), (1, 2));
            })
            .unwrap();
        });
    }
}

#[cfg(unix)]
#[test]
fn retained_history_reaches_the_next_operation_only_for_unchanged_files() {
    use std::fs::{File, FileTimes};
    let dir = tempfile::tempdir().unwrap();
    let roots = [dir.path().to_path_buf()];
    let path = dir.path().join("rollout-a.jsonl");
    let bytes = |id: &str| {
        format!("{{\"type\":\"session_meta\",\"payload\":{{\"id\":\"{id}\"}}}}\n").into_bytes()
    };
    // One operation as the app runs it: resume, scan inside the ticket, retain.
    let operation = || {
        let mut history = RepairHistory::resume();
        let seen = history.run(|| {
            with_full_scope(&roots, 1024, || {
                let o = read(&path).unwrap().unwrap();
                validate().unwrap();
                (o.first_meta.as_ref().unwrap()["payload"]["id"].clone(), metrics().0)
            })
            .unwrap()
        });
        history.retain();
        seen
    };
    fs::write(&path, bytes("1")).unwrap();
    assert_eq!(operation(), ("1".into(), 1));
    assert_eq!(operation(), ("1".into(), 0));
    let before = fs::metadata(&path).unwrap();
    fs::write(&path, bytes("2")).unwrap();
    File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_times(FileTimes::new().set_modified(before.modified().unwrap()))
        .unwrap();
    assert_eq!(fs::metadata(&path).unwrap().len(), before.len());
    assert_eq!(operation(), ("2".into(), 1));
    assert_eq!(operation(), ("2".into(), 0));
}

#[test]
fn shared_repair_positions_preserve_crlf_last_meta_and_foreign_settings_rejection() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rollout-a.jsonl.zst");
    let db = dir.path().join("state.sqlite");
    let conn = rusqlite::Connection::open(&db).unwrap();
    conn.execute_batch("CREATE TABLE threads(id TEXT PRIMARY KEY,model_provider TEXT,model TEXT,rollout_path TEXT,archived INTEGER,source TEXT)").unwrap();
    conn.execute(
        "INSERT INTO threads VALUES ('a','openai','x',?1,0,'cli')",
        [path.to_str().unwrap()],
    )
    .unwrap();
    drop(conn);
    let plan = || {
        repair::plan_provider_convergence(
            std::slice::from_ref(&db),
            repair::ProviderTarget::Official,
            dir.path(),
        )
    };
    let mut ticket = RepairHistory::default();
    for (owner, provider) in [("a", "aimai1"), ("b", "openai")] {
        let meta = serde_json::json!({"type":"session_meta","payload":{"id":"a","model_provider":provider}});
        let settings = serde_json::json!({"type":"event_msg","payload":{"type":"thread_settings_applied","thread_id":owner,"thread_settings":{"model_provider_id":provider}}});
        let body = format!("{meta}\r\n{settings}\n{{\"unrelated\":1}}\n{meta}\r\n{settings}\n");
        fs::write(&path, zstd::stream::encode_all(body.as_bytes(), 1).unwrap()).unwrap();
        let expected = plan();
        ticket.run(|| {
            with_full_scope(&[dir.path().into()], 8192, || {
                read(&path).unwrap().unwrap();
            })
            .unwrap();
            let actual = plan();
            if owner == "b" {
                let err = actual.unwrap_err().to_string();
                assert!(err.contains("another task"), "{err}");
                assert_eq!(err, expected.unwrap_err().to_string());
            } else {
                let actual = actual.unwrap();
                assert_eq!(actual.files.len(), 1);
                assert_eq!(
                    serde_json::to_vec(&actual).unwrap(),
                    serde_json::to_vec(&expected.unwrap()).unwrap()
                );
            }
        });
    }
}

#[test]
fn repair_history_rechecks_base_membership_and_plain_file_preference() {
    let dir = tempfile::tempdir().unwrap();
    let roots = [dir.path().to_owned()];
    let path = dir.path().join("rollout-main.jsonl.zst");
    let base = "01234567-89ab-cdef-0123-456789abcdef";
    let meta = serde_json::json!({"ordinal":1,"type":"session_meta","payload":{"id":"main","history_base":{"thread_id":base,"end_ordinal_exclusive":1}}});
    fs::write(
        &path,
        zstd::stream::encode_all(format!("{meta}\n").as_bytes(), 1).unwrap(),
    )
    .unwrap();
    let mut ticket = RepairHistory::default();
    let check = |missing| {
        with_full_scope(&roots, 4096, || {
            let summary = read(&path).unwrap().unwrap();
            assert_eq!(summary.full_history().unwrap().missing_base_refs, missing);
            validate().unwrap();
        })
        .unwrap()
    };
    ticket.run(|| {
        check(1);
        fs::write(dir.path().join(format!("rollout-{base}.jsonl")), b"{}\n").unwrap();
        check(0);
        with_full_scope(&roots, 4096, || {
            read(&path).unwrap().unwrap();
            fs::write(path.with_extension(""), b"{}\n").unwrap();
            assert!(validate().unwrap_err().contains("representation changed"));
            assert!(prepared(&path).is_none());
        })
        .unwrap();
    });
}
