#[macro_export]
macro_rules! t {
    // --------------------------------------------------
    // Normal
    // --------------------------------------------------
    ($i18n:expr, $key:literal $(, $mod:ident)?) => {
        $crate::t!(@mod $i18n.t($key) $(, $mod)?)
    };

    ($i18n:expr, $key:literal, { $($k:ident => $v:expr),* $(,)? } $(, $mod:ident)?) => {
        $crate::t!(
            @mod
            $i18n.t_with_args($key, &[ $((stringify!($k), &$v as &dyn ToString)),* ])
            $(, $mod)?
        )
    };

    // --------------------------------------------------
    // Gender
    // --------------------------------------------------
    ($i18n:expr, $key:literal, gender = $gender:expr $(, $mod:ident)?) => {
        $crate::t!(@mod $i18n.t_with_gender($key, $gender) $(, $mod)?)
    };

    ($i18n:expr, $key:literal, gender = $gender:expr, { $($k:ident => $v:expr),* $(,)? } $(, $mod:ident)?) => {
        $crate::t!(
            @mod
            $i18n.t_with_gender_and_args(
                $key,
                $gender,
                &[ $((stringify!($k), &$v as &dyn ToString)),* ],
            )
            $(, $mod)?
        )
    };

    // --------------------------------------------------
    // Gender + Plural
    // --------------------------------------------------
    ($i18n:expr, $key:literal, gender = $gender:expr, $count:expr $(, $mod:ident)?) => {
        $crate::t!(
            @mod
            $i18n.t_with_gender_and_plural($key, $gender, $count as usize)
            $(, $mod)?
        )
    };

    // --------------------------------------------------
    // Plural
    // --------------------------------------------------
    ($i18n:expr, $key:literal, $count:expr $(, $mod:ident)?) => {
        $crate::t!(@mod $i18n.t_with_plural($key, $count as usize) $(, $mod)?)
    };

    ($i18n:expr, $key:literal, $count:expr, { $($k:ident => $v:expr),* $(,)? } $(, $mod:ident)?) => {
        $crate::t!(
            @mod
            $i18n.t_with_plural_args(
                $key,
                $count as usize,
                &[ $((stringify!($k), &$v as &dyn ToString)),* ],
            )
            $(, $mod)?
        )
    };

    // --------------------------------------------------
    // Modifiers
    // --------------------------------------------------
    (@mod $val:expr) => {
        $val
    };
    (@mod $val:expr, uppercase) => {
        $val.to_uppercase()
    };
    (@mod $val:expr, lowercase) => {
        $val.to_lowercase()
    };
    (@mod $val:expr, trim) => {
        $val.trim().to_string()
    };
}

pub(crate) use t;
