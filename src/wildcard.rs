//! Wildcard permissions, such as `posts.*`.

/// Returns whether the granted permission covers `permission`.
///
/// Names are split into parts at dots. A `*` part matches any one part, and a final `*` matches
/// every remaining part, so `posts.*` covers `posts.update` and `posts.comments.delete`, `*.view`
/// covers `posts.view`, and `*` covers everything. Permission checks use this rule while
/// `PERMISSION_WILDCARDS` is on:
///
/// ```
/// use crenspire_permission::matches;
///
/// assert!(matches("posts.*", "posts.update"));
/// assert!(matches("*.view", "posts.view"));
/// assert!(!matches("posts.update", "posts.delete"));
/// assert!(!matches("posts.*", "posts"));
/// ```
#[must_use]
pub fn matches(granted: &str, permission: &str) -> bool {
    if granted == permission {
        return true;
    }

    let have: Vec<&str> = granted.split('.').collect();
    let want: Vec<&str> = permission.split('.').collect();
    for (index, part) in have.iter().enumerate() {
        if *part == "*" && index == have.len() - 1 {
            return want.len() >= have.len();
        }
        match want.get(index) {
            Some(wanted) if *part == "*" || part == wanted => {}
            _ => return false,
        }
    }

    have.len() == want.len()
}

#[cfg(test)]
mod tests {
    use super::matches;

    #[test]
    fn wildcards_cover_more_specific_permissions() {
        let cases = [
            ("posts.update", "posts.update", true),
            ("posts.update", "posts.delete", false),
            ("posts.*", "posts.update", true),
            ("posts.*", "posts.comments.delete", true),
            ("posts.*", "posts", false),
            ("*.view", "posts.view", true),
            ("*.view", "posts.update", false),
            ("*", "anything.at.all", true),
            ("posts", "posts.update", false),
            ("posts.*.delete", "posts.comments.delete", true),
            ("posts.*.delete", "posts.comments.update", false),
        ];

        for (granted, permission, expected) in cases {
            assert_eq!(
                matches(granted, permission),
                expected,
                "matches({granted:?}, {permission:?})"
            );
        }
    }
}
