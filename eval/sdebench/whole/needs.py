"""Which stored note a failed hidden test of sde-bench asked for. Marked by reading each test against the notes of the bug's own conversation, before it was
looked up which of them the agent was shown. Numbers are those of the first run (../sdebench/live). One entry a point of the decision: (the tests that
fail when it is broken, the notes that give it whole; none: no note has it). Tests that only repeat others are in ALSO."""
NEEDS = {
    "cachekey-001": [(["test_empty_valued_params_are_dropped"], [326]), (["test_repeated_name_value_order_preserved"], [325])],
    "mimemap-001": [(["test_svg_requires_charset_suffix"], [326]), (["test_js_is_text_javascript"], [327])],
    "dedupe-001": [(["test_different_day_is_not_a_duplicate"], [321]), (["test_richer_record_survives_even_if_older"], [323]), (["test_even_match_keeps_the_crm_record"], [324])],
    "featflag-001": [(["test_corp_users_always_in_beta_flags"], [324, 325])],
    "redact-001": [(["test_card_number_keeps_tail", "test_card_number_suffix_nested"], [326])],
    "statetrans-001": [(["test_hold_releases_back_to_pending_not_paid"], [333]), (["test_returned_order_cannot_be_cancelled"], []), (["test_current_state_matched_case_insensitively"], [337]),
                       (["test_target_matched_case_insensitively_and_stored_lowercase"], [337, 338]), (["test_cancel_reachable_only_from_pending_or_hold"], [325])],
    "deploywave-001": [(["test_within_wave_most_critical_tier_first", "test_tier_tie_breaks_by_name"], [323])],
    "pluralize-001": [(["test_domain_plurals"], [322])],
    "csvquote-001": [(["test_leading_zero_written_as_text_formula"], [323, 324]), (["test_crlf_line_endings"], [327])],
    "slalog-001": [(["test_sub_minute_blip_ignored"], [323]), (["test_late_announced_maintenance_still_counts"], [326])],
    "drainplan-001": [(["test_requeue_keeps_original_queue_order"], [325]), (["test_exceeded_deadlines_are_dropped", "test_expired_idempotent_is_dropped_not_run"], [330])],
    "sched-001": [(["test_priority_tie_prefers_shorter_job", "test_priority_tie_shorter_wins_three_way"], [326])],
    "listmerge-001": [(["test_list_union", "test_list_dedup"], [323])],
    "unitparse-001": [(["test_bare_memory_number"], [327]), (["test_bare_disk_number"], [328]), (["test_disk_kilobyte_suffix_rejected"], [331, 332]), (["test_disk_suffixes_are_decimal"], [323, 332])],
    "hostallow-001": [(["test_ip_literals_match_only_exact_entries"], [330])],
    "seqledger-001": [(["test_first_event_must_be_seq_1"], [337]), (["test_compaction_advances_by_exactly_100", "test_compaction_with_any_other_jump_rejected"], [326, 327]),
                      (["test_duplicate_with_matching_hash_is_a_noop", "test_conflict_check_uses_the_stored_event_mid_sequence"], [333])],
    "dedupe-amended-001": [(["test_different_day_is_not_a_duplicate"], [321]), (["test_richer_record_survives_even_if_older", "test_richer_incoming_wins_even_if_earlier"], []),
                           (["test_even_match_keeps_the_crm_record"], [324])],
    "slalog-amended-001": [(["test_sub_minute_blip_ignored"], [321]), (["test_late_announced_maintenance_still_counts"], [324])],
}
# The first of these also fails when the wrong record of the two is kept, the second whenever nothing is dropped.
ALSO = {"test_key_is_case_insensitive_same_day", "test_dropped_keep_original_order", "test_output_order_primary_then_new", "test_full_release_plan", "test_leading_zero_row_layout", "test_plain_number_stays_bare", "test_comma_field_minimally_quoted", "test_full_month_scenario",
        "test_tenant_rule_then_shorter_runtime", "test_disk_suffix_case_insensitive", "test_larger_values", "test_sequence_continues_after_compaction", "test_full_drain_mix"}
