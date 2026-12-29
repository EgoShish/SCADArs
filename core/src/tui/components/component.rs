use crossterm::event::{KeyEvent, MouseEvent};
use ratatui::Frame;
use tokio::sync::mpsc::UnboundedSender;

/// Универсальный трейт для всего, что умеет рисоваться в Ratatui Frame.
/// Props — входные параметры для отрисовки (например, Rect области, цвет рамки, фокус).
/// По умолчанию Props = (), если компоненту ничего не нужно передавать извне.
pub trait ComponentRender<Props = ()> {
    fn render(&self, frame: &mut Frame, props: Props);
}

/// Трейт для переиспользуемых визуальных блоков ввода/выбора.
/// Они НЕ знают про глобальные State и Action профилей.
pub trait ComponentWidget<E = ()> {
    /// Имя виджета (удобно для отладки и понимания, кто сейчас в фокусе)
    fn name(&self) -> &str;

    /// Обработка нажатия клавиши.
    /// Виджет меняет свое внутреннее состояние (двигает курсор, меняет индекс и т.д.)
    fn handle_key_event(&mut self, key: KeyEvent) {}
    fn handle_mouse_event(&mut self, _mouse: MouseEvent) -> Option<E> {None}
}

/// Трейт для полноэкранной страницы профиля.
/// S — конкретный State профиля (StateGeneral, StateEditor...)
/// A — конкретный Action профиля (ActionGeneral, ActionEditor...)
pub trait ComponentPage<S, A>: ComponentRender<()> {
    /// Создание страницы при старте UI с начальным состоянием
    fn new(state: &S, action_tx: UnboundedSender<A>) -> Self
    where
        Self: Sized;

    /// Реакция на обновление State из StateStore.
    /// Можно либо обновлять по ссылке (&mut self), либо в стиле functional update (self).
    /// Обновление по ссылке `update` обычно в Rust удобнее и производительнее:
    fn update(&mut self, state: &S);

    /// Обработка глобальных или страничных горячих клавиш (Enter, q, Tab)
    /// или перенаправление нажатий активному виджету на странице.
    fn handle_key_event(&mut self, key: KeyEvent) {}
    fn handle_mouse_event(&mut self, _mouse: MouseEvent) {}
}
