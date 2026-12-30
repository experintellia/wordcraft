# Fork patches and their regression tests

_Last updated: 2026-12-23 (ported onto upstream `main` after its October 2026 move to the craft framework; merged with upstream again on 2026-12-23)_

Every change this fork (`experintellia/wordcraft`, branch `webxdc`) carries on top of upstream, and
the automated tests that pin it, so a rebase can't drop a fix unnoticed. Short hashes are the
commits as they were on `webxdc` at tag `v0.9.0-webxdc.1` (before this rebase); after a rebase the
subjects stay the same. The machine-readable list is
[`packaging/webxdc/fork-tests.txt`](../packaging/webxdc/fork-tests.txt) (`<package> <test name as
cargo test -- --list prints it>`, grouped under `# <commit> <subject>`): CI fails when a listed test
is gone or fails.

Notes: "CI only" / "docs only" changes have nothing to test; "manual only" marks code that runs only
inside the wasm build in a messenger (`apps/wordcraft-web/src/web/*.rs`), checked by hand with the
built `.xdc` before a merge; "packaging check" is `packaging/webxdc/package.sh`'s own checks.

| Commit | Fix | Regression test(s) | Notes |
|---|---|---|---|
| 6fc848bfd | Docs: this is a fork, never interact with upstream | — | docs only (fork rules in AGENTS.md/CLAUDE.md) |
| c38184e46 | webxdc: package WordCraft as a webxdc app, fit the messenger and the phone | `wordcraft-ui-egui` `backstage::tests::a_single_document_host_offers_no_other_documents_files_or_printing`<br>`wordcraft-ui-egui` `backstage::tests::a_phone_keeps_dialogs_and_the_file_pages_on_screen` | packaging check (`package.sh`, `.xdc` contents); wasm size/glow and the webxdc JS bridge: manual only (wasm-only code) |
| 42e49b677 | webxdc: shared editing in a chat | `wordcraft-web` `collab::patch::tests::a_patch_makes_one_document_into_the_other`<br>`wordcraft-web` `collab::patch::tests::a_patch_is_refused_once_the_same_thing_changed`<br>`wordcraft-web` `collab::patch::tests::hostile_patches_are_refused`<br>`wordcraft-web` `collab::rebase::tests::typing_before_a_position_moves_it`<br>`wordcraft-web` `collab::rebase::tests::same_spot_stays_before_the_insertion`<br>`wordcraft-web` `collab::rebase::tests::splits_merges_and_new_paragraphs_shift_paths`<br>`wordcraft-web` `collab::rebase::tests::deleted_text_collapses_and_parts_follow_their_new_ids`<br>`wordcraft-web` `collab::rebase::tests::a_position_between_two_changes_keeps_its_place`<br>`wordcraft-web` `collab::rebase::tests::hostile_paths_never_panic`<br>`wordcraft-web` `collab::tests::typing_in_different_paragraphs_merges`<br>`wordcraft-web` `collab::tests::typing_in_the_same_paragraph_lands_where_each_meant`<br>`wordcraft-web` `collab::tests::a_split_and_typing_after_it_merge`<br>`wordcraft-web` `collab::tests::the_selection_follows_others_edits`<br>`wordcraft-web` `collab::tests::author_time_and_autocorrect_travel_with_the_op`<br>`wordcraft-web` `collab::tests::concurrent_comments_and_replies_keep_their_threads`<br>`wordcraft-web` `collab::tests::undo_takes_back_only_your_own_changes`<br>`wordcraft-web` `collab::tests::undo_is_refused_once_someone_changed_the_same_paragraph`<br>`wordcraft-web` `collab::tests::typing_is_shared_as_one_op_once_it_pauses`<br>`wordcraft-web` `collab::tests::an_op_that_cant_run_again_carries_its_change`<br>`wordcraft-web` `collab::tests::hostile_ops_are_refused`<br>`wordcraft-web` `collab::tests::layout_dependent_results_are_the_same_everywhere`<br>`wordcraft-web` `collab::tests::random_concurrent_edits_converge`<br>`wordcraft-web` `collab::tests::every_member_starts_from_the_same_blank_document`<br>`wordcraft-web` `collab::tests::an_edit_too_big_to_share_is_taken_back`<br>`wordcraft-web` `collab::tests::an_opened_file_travels_as_its_bytes_and_names_the_document`<br>`wordcraft-web` `collab::tests::only_editing_preferences_travel`<br>`wordcraft-engine` `tests::the_journal_records_top_level_edits_as_they_ran_and_leaves_undo_to_the_host`<br>`wordcraft-ui-egui` `peers::tests::peers_draw_even_with_positions_this_document_lacks` | the realtime/sendUpdate bridge (`webxdc.rs`): manual only |
| 6c884631c | webxdc: review fixes for saving to the chat, the phone fit and the loader check | `wordcraft-ui-egui` `backstage::tests::a_copy_sent_to_the_chat_is_saved_only_once_the_messenger_took_it` | phone fit after the Start screen (`web.rs`) and the loader check (`package.sh`): manual only / packaging check |
| cb5573b01 | M-webxdc.2: shared editing review fixes | `wordcraft-web` `collab::tests::a_patch_lands_in_the_right_block_while_others_edit`<br>`wordcraft-web` `collab::tests::an_edit_in_a_story_someone_deleted_does_nothing`<br>`wordcraft-web` `collab::tests::an_op_that_crashed_before_is_left_out`<br>`wordcraft-web` `collab::tests::an_edit_nobody_stored_can_be_stored_by_whoever_has_it` |  |
| e82ad967c | M-webxdc.3: character ids for concurrent typing | `wordcraft-web` `collab::ids::tests::typed_characters_keep_their_place_through_others_typing`<br>`wordcraft-web` `collab::ids::tests::backspace_delete_splits_and_merges_keep_ids`<br>`wordcraft-web` `collab::ids::tests::hostile_anchors_and_paths_never_panic`<br>`wordcraft-web` `collab::tests::typing_on_at_the_same_spot_keeps_each_ones_words_together`<br>`wordcraft-web` `collab::tests::interleaved_typing_at_one_spot_stays_in_each_ones_order`<br>`wordcraft-web` `collab::tests::timing_a_late_joiner_replays_a_long_log` |  |
| c9bc30166 | M-webxdc.ci: drop the Printing, Nix and SonarCloud workflows | — | CI only |
| e98e71460 | M-webxdc.3: review fixes for character ids | `wordcraft-web` `collab::ids::tests::formatting_keeps_ids_and_a_new_table_doesnt_take_a_paragraph_start`<br>`wordcraft-web` `collab::tests::a_table_put_where_someone_types_doesnt_take_the_typing` |  |
| fad9c40b6 | M-webxdc.4: a range's start travels as its first character | `wordcraft-web` `collab::ids::tests::a_character_is_found_before_and_after`<br>`wordcraft-web` `collab::tests::deleting_a_range_keeps_what_others_type_in_front_of_it` |  |
| 824ae8d0e | M-webxdc.5: pastes and Paste Formatting run again elsewhere | `wordcraft-web` `collab::tests::a_paste_and_paste_formatting_merge_with_typing_in_the_same_paragraph` |  |
| aed994c9d | M-webxdc.5: send the clipboard only when a paste read it | `wordcraft-web` `collab::tests::a_paste_sends_the_clipboard_only_when_it_read_it` |  |
| de767356b | M-webxdc.4: range review follow-ups | `wordcraft-web` `collab::tests::a_range_keeps_out_what_others_type_in_front_of_it_forward_and_in_tables`<br>`wordcraft-web` `collab::tests::enter_at_the_start_of_a_range_deleted_meanwhile_still_converges` |  |
| 2a2251171 | M-webxdc.4: is_multiple_of in the fuzz's range edits (Clippy) | — | test-only change (Clippy) |
| 743d5479b | M-webxdc.4: review nits on the range follow-ups | — | test-only nits |
| 2419ce100 | Upstream: fork patches checked against upstream's changes | `wordcraft-ui-egui` `keytips::tests::in_a_chat_alt_1_is_the_first_quick_access_button_shown`<br>`wordcraft-web` `collab::tests::quick_parts_travel_with_the_document`<br>`wordcraft-web` `collab::tests::hostile_ops_are_refused`<br>`wordcraft-ui-egui` `backstage::tests::a_single_document_host_offers_no_other_documents_files_or_printing`<br>`wordcraft-web` `collab::tests::a_paste_sends_the_clipboard_only_when_it_read_it` | chat name as author after prefs restore (`webxdc.rs`): manual only (wasm-only code); Quick Parts in patches: also `collab::tests::every_saved_field_travels` |
| 2abaaccdb | CI: run on webxdc, lint the wasm web app, allow 90 minutes | — | CI only |
| fa4b2efdf | M-webxdc.ios: a tap on the page or a text field opens the keyboard on iOS | `wordcraft-ui-egui` `a_tap_on_the_page_places_the_caret_with_the_keyboard_up`<br>`wordcraft-ui-egui` `a_tap_on_a_text_field_focuses_it_with_the_keyboard_up`<br>`wordcraft-ui-egui` `desktops_are_unchanged`<br>`wordcraft-ui-egui` `touch_typing::every_text_field_shown_is_a_text_zone` |  |
| d6c32582d | M-webxdc.ios: review fixes for typing on touch screens | `wordcraft-ui-egui` `touch::tests::a_page_is_cut_around_what_covers_it`<br>`wordcraft-ui-egui` `a_dialog_over_the_page_cuts_a_hole_in_the_text_input`<br>`wordcraft-ui-egui` `a_hardware_key_on_the_page_takes_the_platform_text_input`<br>`wordcraft-ui-egui` `a_mouse_click_on_the_page_takes_the_platform_text_input_a_finger_tap_does_not` |  |
| 47c6166e4 | M-webxdc.ios: menus keep their dismissing tap; first tap after a mouse types | `wordcraft-ui-egui` `a_menu_open_leaves_the_page_to_dismiss_it`<br>`wordcraft-ui-egui` `a_tap_that_reaches_the_canvas_on_a_page_opens_the_keyboard` |  |
| 8c5982662 | M-webxdc.release: changelog and fork release tags | — | release docs/CI only |
| 996a1973c | M-webxdc.ci: no debuginfo in CI, run pushes only on webxdc | — | CI only |
| d89d63c34 | M-webxdc.review: crafted updates, reused op numbers, the chat host | `wordcraft-web` `collab::tests::op_numbers_are_not_reused_after_a_restart`<br>`wordcraft-web` `collab::tests::an_update_that_crashed_before_is_left_out` | the chat host part (`webxdc.rs`): manual only |
| 572baa58f | M-webxdc.review: phone layout only on the web, Options and Export on a phone | `wordcraft-ui-egui` `a_narrow_desktop_window_keeps_the_desktop_layout`<br>`wordcraft-ui-egui` `backstage::tests::a_phone_shows_options_in_one_column_and_export_fits`<br>`wordcraft-ui-egui` `backstage::tests::in_a_chat_export_has_print_markup_and_no_community_link` |  |
| cb62f9455 | M-webxdc.review: Undo after others' deletions, hostile runs in patches | `wordcraft-web` `collab::patch::tests::hostile_runs_in_a_patch_are_repaired`<br>`wordcraft-web` `collab::tests::undo_looks_for_its_paragraphs_however_far_they_moved`<br>`wordcraft-web` `collab::tests::a_refused_undo_is_not_offered_again_as_a_redo` |  |
| c027c02ff | M-webxdc.release: changelog limits and docs after the review | — | release docs only |
| 05005e5fc | M-webxdc.review: forged op numbers, held typing's number, note separators | `wordcraft-web` `collab::patch::tests::hostile_runs_in_note_separators_are_repaired`<br>`wordcraft-web` `collab::tests::a_forged_op_number_leaves_a_members_numbering_alone` |  |
| ca9d90641 | M-webxdc.release: the on-screen keyboard in the changelog | — | changelog only |
| 11fd4e69f | M-webxdc.release: release from a tag's own commit, changelog notes for UI releases, fields beside a menu | `wordcraft-ui-egui` `a_menu_open_leaves_the_page_to_dismiss_it` | release workflow part: CI only |
| dd5eb1506 | M-webxdc.touch: a finger drag scrolls the page; a long press selects | `wordcraft-ui-egui` `a_finger_drag_scrolls_the_page_and_leaves_the_caret`<br>`wordcraft-ui-egui` `a_finger_drag_scrolls_sideways_on_a_page_wider_than_the_window_and_keeps_the_keyboard`<br>`wordcraft-ui-egui` `a_fling_coasts_on_and_a_new_touch_stops_it`<br>`wordcraft-ui-egui` `a_finger_tap_on_the_page_places_the_caret`<br>`wordcraft-ui-egui` `a_tap_the_text_input_takes_leaves_the_caret_to_it`<br>`wordcraft-ui-egui` `a_long_press_selects_the_word_and_a_drag_extends_it`<br>`wordcraft-ui-egui` `a_long_press_lifted_opens_the_context_menu_on_the_word`<br>`wordcraft-ui-egui` `a_mouse_drag_still_selects_on_desktops` |  |
| 472893d1c | M-webxdc.touch: review fixes for finger gestures on the page | `wordcraft-ui-egui` `a_finger_whose_end_was_lost_doesnt_lock_the_page`<br>`wordcraft-ui-egui` `a_pinch_ends_and_one_finger_scrolls_again`<br>`wordcraft-ui-egui` `a_finger_on_the_ribbon_passes_through`<br>`wordcraft-ui-egui` `a_cancelled_long_press_opens_no_menu`<br>`wordcraft-ui-egui` `a_double_tap_with_the_keyboard_down_selects_the_word`<br>`wordcraft-ui-egui` `a_swipe_turns_the_page_in_read_mode` |  |
| 32182d52f | M-webxdc.touch: dropping a lost gesture keeps queued input and pinch ends | `wordcraft-ui-egui` `a_long_press_is_a_pointer_press_for_egui_not_a_touch`<br>`wordcraft-ui-egui` `a_finger_landing_right_after_a_tap_leaves_no_button_pressed`<br>`wordcraft-ui-egui` `a_finger_landing_right_after_a_long_press_leaves_no_button_pressed`<br>`wordcraft-ui-egui` `a_pinch_whose_ends_were_lost_leaves_no_touches` |  |
| 015511987 | M-webxdc.touch: a lost finger passing through releases egui's pointer | `wordcraft-ui-egui` `a_finger_passing_through_whose_end_was_lost_leaves_the_page_to_scroll` |  |
| 559ab616e | M-webxdc.touch: pinch zooms wherever the fingers land; review fixes | `wordcraft-ui-egui` `a_pinch_zooms_a_one_page_document_wherever_the_fingers_land`<br>`wordcraft-ui-egui` `a_pinch_zooms_a_two_page_document_too`<br>`wordcraft-ui-egui` `a_pinch_zooms_with_the_keyboard_up_and_down`<br>`wordcraft-ui-egui` `a_finger_on_file_is_files_own`<br>`wordcraft-ui-egui` `a_fling_stops_when_file_opens`<br>`wordcraft-ui-egui` `a_pen_selects_as_with_a_mouse`<br>`wordcraft-ui-egui` `a_finger_on_the_scroll_bar_drags_it` |  |
| ca33e7ea4 | M-webxdc.touch: the scroll-bar strip is the bars'; review leftovers | `wordcraft-ui-egui` `a_tap_by_the_edges_of_the_view_places_a_caret`<br>`wordcraft-ui-egui` `a_finger_passing_through_lifted_in_the_frame_a_page_finger_lands_releases_the_pointer` |  |
| 27f8f78bd | M-webxdc.touch: touch scrolling in the changelog | — | changelog only |
| 2a5f0a8f0 | M-webxdc.touch: a toolbar button keeps the keyboard up while it is up | `wordcraft-ui-egui` `a_mini_toolbar_button_keeps_the_keyboard_up_while_it_is_up`<br>`wordcraft-ui-egui` `a_mini_toolbar_button_brings_no_keyboard_up_while_it_is_down`<br>`wordcraft-ui-egui` `a_ribbon_button_keeps_the_keyboard_up_while_it_is_up` |  |
| 8e6fcafd3 | M-webxdc.touch: the ribbon test is a guard | `wordcraft-ui-egui` `a_ribbon_button_keeps_the_keyboard_up_while_it_is_up` |  |
| 3613c780e | M-webxdc.release: v0.9.0-webxdc.1 dated | — | changelog only |
| (this rebase) | M-webxdc.tests: regression tests for the phone, chat and text-field fixes | see 6c884631c, 572baa58f, 2419ce100, fa4b2efdf | The text-field guard found Options' Initials field without a text zone; fixed. |

## Port onto upstream's craft framework (December 2026)

Upstream moved WordCraft onto its craft framework on 2026-10-26 (the UI split into `app/*.rs`, craft
widgets, dialogs and page view, a measuring pass before each real pass, the web app on craft's
`Host` and `Files`), so the fork was re-ported onto upstream `main` instead of rebased commit by
commit. Every fix above kept its behaviour and its test; what changed:

- The touch integration tests live in one binary, `crates/ui-egui/tests/it/` (`touch_typing.rs`,
  `desktop_narrow_window.rs`), so their names start with `touch_typing::` / `desktop_narrow_window::`.
  `fork-tests.txt` has the current names; the table keeps the original ones.
- Text zones: craft draws the text fields, so they are found from egui's focus candidates (marked
  text or holding a text-edit state), plus explicit `touch::text_zone` marks for the craft boxes
  drawn idle (title-bar search, the ribbon and mini-toolbar font boxes). The guard is
  `touch_typing::every_text_field_shown_is_a_text_zone`, over the accessibility tree.
- Keyboard gating runs in an egui plugin's output hook, after craft writes the text-input request
  at the end of the pass. Finger scrolling moves the page view's offset directly (wheel events are
  scaled by craft's wheel speed). Read Mode swipes turn pages in the app.
- Saving to the chat is `XdcFiles`, a craft `Files` service (`apps/wordcraft-web/src/web/webxdc.rs`):
  a copy sent to the chat answers `Downloaded`, so upstream's save bookkeeping marks it saved only
  then, and `Failed` leaves it unsaved.
- On a phone, Options shows its pages as one column of cards (craft's `PreferencesLayout::Cards`)
  instead of a page menu.
- Paste Formatting shares what it reads: the brush, or else Copy Formatting's pick, which upstream
  now keeps apart.
- `yrs` moves to 0.28.2, which no longer panics on the fuzz-found update the crash guard was
  tested with. `an_update_that_crashed_before_is_left_out` now injects the panic through a
  test-only hook where `Collab::remote` applies an update, so it no longer depends on a yrs bug.
- Read Mode reflowing in the measuring pass (it walked the columns back every frame) was fixed
  here first, then upstream fixed it the same way; upstream's fix is kept.
  `touch_typing::a_swipe_turns_the_page_in_read_mode` covers it.
- Upstream's `Session::run_depth` counts dispatches for the Normal template queue; the journal's
  own top-level counter is `journal_depth`, so neither changes what the other sees.
- The Dec 8 port lost two phone fits of c38184e46 that no test covered: no rulers on a phone, and
  a narrower File menu (so Options and Info aren't cut off). Both are back, and
  `backstage::tests::a_phone_keeps_dialogs_and_the_file_pages_on_screen` now checks them.
- On a touch screen, a text field focused without a tap (the phone's Font group focuses its size
  box) asks for no keyboard until it is tapped:
  `touch_typing::a_text_field_focused_without_a_tap_leaves_the_keyboard_down`. A tap that lands on
  the field itself (not on the shell's input) still brings the keyboard up:
  `touch_typing::a_tap_that_reaches_a_text_field_brings_the_keyboard_up`.
- New guard: `collab::tests::every_saved_field_travels` fails when the document gains a saved field
  that shared editing doesn't send. It replaces the compile-time field list in `patch.rs`, which a
  private field upstream added to `Document` made unable to catch anything.

## No ArtCraft branding (December 2026)

Upstream's `docs/brand/LICENSE-brand.txt` asks a modified version to remove the ArtCraft marks and not to
present itself as an ArtCraft product; saying in plain text that it is based on WordCraft by the ArtCraft
team is fine. So this fork deletes `docs/brand/`, the Discord button, link, command (`ui.discord`),
option and icons, and the links to getartcraft.com in About, the sample document, LaTeX exports and the
MCP server's instructions.

- About's text and links: `credits::unbranded_tests::about_credits_upstream_and_carries_no_artcraft_links_in_any_language`.
- Translations come from craft-i18n unchanged; `crates/ui-egui/build.rs` (`unbranded`) embeds copies
  without the branded rows: `i18n::tests::the_embedded_catalogs_carry_no_artcraft_links`.
- LaTeX exports: `tests::latex_round_trip` in `wordcraft-formats`.
- The built package: `packaging/webxdc/check-xdc.sh` fails on the logo, a Discord link or
  getartcraft.com in any file, the wasm unpacked. `package.sh` rewrites the one address a dependency
  (craft-latex) compiles in.
- When merging upstream, keep `docs/brand/` deleted and run that check: new branded strings fail it.

## Rebase procedure

1. Check this table: every fork fix has a test here (or a note why not), and the tests pass on
   `webxdc` before the rebase.
2. Rebase onto upstream `main`, resolve conflicts, run `cargo xtask ci` and `cargo test -p wordcraft-web`.
3. Open a pull request against `webxdc` (Issues are off on this fork: track the work there).
4. Build the `.xdc` (`packaging/webxdc/package.sh`), test it by hand in a chat with the steps in
   the pull request, and merge only after that.
