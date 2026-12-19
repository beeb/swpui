use std::{fs, slice};

use crate::{
    app::App, config::MatchMode, hash::FileHash, replace, search::FileMatches, types::MatchInfo,
};

/// The result of a write by `apply_to_file`.
struct ApplyResult {
    /// Length of the file content before the replacement.
    old_len: usize,

    /// The new file content.
    content: String,
}

impl App {
    pub fn toggle_skip_file(&mut self) {
        let sel = self.selected_file();
        let Some(fm) = self.results.get_mut(sel) else {
            return;
        };
        let all_skipped = fm.matches.iter().all(|m| m.skip);
        for m in &mut fm.matches {
            m.skip = !all_skipped;
        }
    }

    pub fn apply_all(&mut self) {
        let replacement =
            replace::effective_replacement(self.replace_input.text(), self.options.match_mode);
        let mut to_remove = Vec::with_capacity(self.results.len());
        for (i, fm) in self.results.iter().enumerate() {
            if fm.active_match_count() == 0 {
                continue;
            }
            if let Err(e) =
                Self::apply_to_file(fm, &fm.matches, &replacement, self.options.match_mode)
            {
                self.status_message = Some(format!("{}: {e}", fm.path.display()));
            } else {
                to_remove.push((i, fm.path.clone()));
            }
        }
        if to_remove.len() == self.results.len() {
            self.drop_results_in_background();
        } else {
            for (i, p) in to_remove.into_iter().rev() {
                self.results.swap_remove(i);
                self.invalidate_preview_for(&p);
            }
            self.results.sort_unstable_by(|a, b| a.path.cmp(&b.path));
        }
        self.clamp_selection();
        self.dispatch_preview();
    }

    pub fn apply_file(&mut self) {
        let sel = self.selected_file();
        let replacement =
            replace::effective_replacement(self.replace_input.text(), self.options.match_mode);
        let Some(fm) = self.results.get(sel) else {
            return;
        };
        let path_to_remove = fm.path.clone();
        if fm.active_match_count() > 0
            && let Err(e) =
                Self::apply_to_file(fm, &fm.matches, &replacement, self.options.match_mode)
        {
            self.status_message = Some(e.to_string());
        } else {
            self.results.remove(sel);
            self.invalidate_preview_for(&path_to_remove);
            self.clamp_selection();
            self.dispatch_preview();
        }
    }

    pub fn apply_single_match(&mut self) {
        let sel = self.selected_file();
        let replacement =
            replace::effective_replacement(self.replace_input.text(), self.options.match_mode);
        let Some(fm) = self.results.get_mut(sel) else {
            return;
        };
        let Some(m) = fm.matches.get(self.preview.selected_match()) else {
            return;
        };
        if m.skip {
            return;
        }
        let old_end = m.byte_range.end;
        let res = match Self::apply_to_file(
            fm,
            slice::from_ref(m),
            &replacement,
            self.options.match_mode,
        ) {
            Ok(w) => w,
            Err(e) => {
                self.status_message = Some(format!("{}: {e}", fm.path.display()));
                return;
            }
        };
        // update the other matches
        fm.hash = FileHash::from_bytes(res.content.as_bytes());
        let new_len = res.content.len();
        for m in fm
            .matches
            .iter_mut()
            .filter(|m| m.byte_range.start >= old_end)
        {
            m.byte_range.start = m.byte_range.start + new_len - res.old_len;
            m.byte_range.end = m.byte_range.end + new_len - res.old_len;
        }
        let path_to_remove = fm.path.clone();
        // remove this match from the results
        // if no matches left, remove the file
        fm.matches.remove(self.preview.selected_match());
        if fm.matches.is_empty() {
            self.results.remove(sel);
        }
        self.invalidate_preview_for(&path_to_remove);
        self.clamp_selection();
        self.dispatch_preview();
    }

    /// Apply `matches` to the file of `fm`, unless the file changed since it was searched.
    fn apply_to_file(
        fm: &FileMatches,
        matches: &[MatchInfo],
        replacement: &str,
        mode: MatchMode,
    ) -> anyhow::Result<ApplyResult> {
        let content = fs::read_to_string(&fm.path)?;
        if FileHash::from_bytes(content.as_bytes()) != fm.hash {
            anyhow::bail!("file modified externally, skipping");
        }
        let Some(new_content) = replace::apply_replacements(&content, matches, replacement, mode)
        else {
            anyhow::bail!("invalid match offsets, skipping");
        };
        replace::write_file(&fm.path, &new_content)?;
        Ok(ApplyResult {
            old_len: content.len(),
            content: new_content,
        })
    }
}
