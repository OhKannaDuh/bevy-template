use std::marker::PhantomData;

use bevy::ecs::system::{Res, SystemParam};
use bevy_intl::I18n;

mod macros;
mod scopes;

#[allow(unused_imports)]
pub use macros::*;

#[allow(unused_imports)]
pub use scopes::*;

pub trait I18nPrefix: Send + Sync + 'static {
    const NAMESPACE: &'static str;
    const PREFIX: &'static str;
}

#[derive(SystemParam)]
pub struct ScopedI18nParam<'w, P: I18nPrefix> {
    i18n: Res<'w, I18n>,
    _marker: PhantomData<P>,
}

#[allow(dead_code)]
impl<P: I18nPrefix> ScopedI18nParam<'_, P> {
    fn key(&self, key: &str) -> String {
        format!("{}.{}", P::PREFIX, key)
    }

    pub fn t(&self, key: &str) -> String {
        self.i18n.translation(P::NAMESPACE).t(&self.key(key))
    }

    pub fn tu(&self, key: &str) -> String {
        self.t(key).to_uppercase()
    }

    pub fn try_t(&self, key: &str) -> Option<String> {
        self.i18n.translation(P::NAMESPACE).try_t(&self.key(key))
    }

    pub fn try_t_with_args(&self, key: &str, args: &[(&str, &dyn ToString)]) -> Option<String> {
        self.i18n
            .translation(P::NAMESPACE)
            .try_t_with_args(&self.key(key), args)
    }

    pub fn has(&self, key: &str) -> bool {
        self.i18n.translation(P::NAMESPACE).has(&self.key(key))
    }

    pub fn t_with_args(&self, key: &str, args: &[(&str, &dyn ToString)]) -> String {
        self.i18n
            .translation(P::NAMESPACE)
            .t_with_args(&self.key(key), args)
    }

    pub fn t_with_plural(&self, key: &str, count: usize) -> String {
        self.i18n
            .translation(P::NAMESPACE)
            .t_with_plural(&self.key(key), count)
    }

    pub fn t_with_plural_args(
        &self,
        key: &str,
        count: usize,
        args: &[(&str, &dyn ToString)],
    ) -> String {
        self.i18n
            .translation(P::NAMESPACE)
            .t_with_plural_args(&self.key(key), count, args)
    }

    pub fn t_with_plural_decimal(
        &self,
        key: &str,
        count: f64,
        args: &[(&str, &dyn ToString)],
    ) -> String {
        self.i18n
            .translation(P::NAMESPACE)
            .t_with_plural_decimal(&self.key(key), count, args)
    }

    pub fn t_with_gender(&self, key: &str, gender: &str) -> String {
        self.i18n
            .translation(P::NAMESPACE)
            .t_with_gender(&self.key(key), gender)
    }

    pub fn t_with_gender_and_args(
        &self,
        key: &str,
        gender: &str,
        args: &[(&str, &dyn ToString)],
    ) -> String {
        self.i18n
            .translation(P::NAMESPACE)
            .t_with_gender_and_args(&self.key(key), gender, args)
    }

    pub fn t_with_gender_and_plural(&self, key: &str, gender: &str, count: usize) -> String {
        self.i18n
            .translation(P::NAMESPACE)
            .t_with_gender_and_plural(&self.key(key), gender, count)
    }
}
