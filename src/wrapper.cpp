#include "wrapper.h"
#include "vstgui/vstgui.h"
#include "vstgui/lib/cframe.h"
#include "vstgui/lib/cview.h"
#include "vstgui/lib/controls/ccontrol.h"
#include "vstgui/lib/cbitmap.h"
#include "vstgui/lib/cfont.h"
#include "vstgui/lib/cdrawcontext.h"

using namespace VSTGUI;

// Helper to convert between our C structs and VSTGUI types
static inline CRect toCRect(VSTGUIRect rect) {
    return CRect(rect.left, rect.top, rect.right, rect.bottom);
}

static inline VSTGUIRect fromCRect(const CRect& rect) {
    VSTGUIRect result;
    result.left = rect.left;
    result.top = rect.top;
    result.right = rect.right;
    result.bottom = rect.bottom;
    return result;
}

static inline CPoint toCPoint(VSTGUIPoint point) {
    return CPoint(point.x, point.y);
}

static inline CColor toCColor(VSTGUIColor color) {
    return CColor(color.red, color.green, color.blue, color.alpha);
}

// Custom control listener that bridges to Rust callbacks
class RustControlListener : public IControlListener {
public:
    RustControlListener(
        void* userData,
        VSTGUIControlValueChangedCallback valueChanged,
        VSTGUIControlBeginEditCallback beginEdit,
        VSTGUIControlEndEditCallback endEdit
    ) : userData(userData),
        valueChangedCallback(valueChanged),
        beginEditCallback(beginEdit),
        endEditCallback(endEdit) {}

    void valueChanged(CControl* control) override {
        if (valueChangedCallback) {
            valueChangedCallback(userData, reinterpret_cast<VSTGUIControl*>(control));
        }
    }

    void controlBeginEdit(CControl* control) override {
        if (beginEditCallback) {
            beginEditCallback(userData, reinterpret_cast<VSTGUIControl*>(control));
        }
    }

    void controlEndEdit(CControl* control) override {
        if (endEditCallback) {
            endEditCallback(userData, reinterpret_cast<VSTGUIControl*>(control));
        }
    }

private:
    void* userData;
    VSTGUIControlValueChangedCallback valueChangedCallback;
    VSTGUIControlBeginEditCallback beginEditCallback;
    VSTGUIControlEndEditCallback endEditCallback;
};

// Helper to convert VSTGUI mouse event to our C struct
static VSTGUIMouseEvent toMouseEvent(const CPoint& where, const CButtonState& buttons) {
    VSTGUIMouseEvent event;
    event.position.x = where.x;
    event.position.y = where.y;
    event.buttons = buttons.getButtonState();
    event.modifiers = buttons.getModifierState();
    return event;
}

// Helper to convert VSTGUI keyboard event to our C struct
static VSTGUIKeyboardEvent toKeyboardEvent(const VstKeyCode& keyCode) {
    VSTGUIKeyboardEvent event;
    event.key_code = keyCode.virt;
    event.character = keyCode.character;
    event.modifiers = keyCode.modifier;
    return event;
}

// Custom view that supports custom drawing from Rust
class RustCustomView : public CView {
public:
    RustCustomView(const CRect& size, void* userData, VSTGUICustomDrawCallback drawCallback)
        : CView(size), userData(userData), drawCallback(drawCallback) {}

    void setDrawCallback(void* userData, VSTGUICustomDrawCallback drawCallback) {
        this->userData = userData;
        this->drawCallback = drawCallback;
    }

    void draw(CDrawContext* context) override {
        if (drawCallback && userData && context) {
            const CRect& rect = getViewSize();
            drawCallback(userData, reinterpret_cast<VSTGUIDrawContext*>(context),
                        rect.left, rect.top, rect.right, rect.bottom);
        }
        CView::draw(context);
    }

private:
    void* userData = nullptr;
    VSTGUICustomDrawCallback drawCallback = nullptr;
};

// Custom view that bridges mouse and keyboard events to Rust callbacks
class RustEventView : public CView {
public:
    RustEventView(const CRect& size) : CView(size) {}

    void setMouseCallbacks(
        void* userData,
        VSTGUIMouseDownCallback mouseDown,
        VSTGUIMouseUpCallback mouseUp,
        VSTGUIMouseMovedCallback mouseMoved,
        VSTGUIMouseDraggedCallback mouseDragged
    ) {
        this->mouseUserData = userData;
        this->mouseDownCallback = mouseDown;
        this->mouseUpCallback = mouseUp;
        this->mouseMovedCallback = mouseMoved;
        this->mouseDraggedCallback = mouseDragged;
    }

    void setKeyboardCallbacks(
        void* userData,
        VSTGUIKeyDownCallback keyDown,
        VSTGUIKeyUpCallback keyUp
    ) {
        this->keyboardUserData = userData;
        this->keyDownCallback = keyDown;
        this->keyUpCallback = keyUp;
    }

    void clearCallbacks() {
        mouseUserData = nullptr;
        mouseDownCallback = nullptr;
        mouseUpCallback = nullptr;
        mouseMovedCallback = nullptr;
        mouseDraggedCallback = nullptr;
        keyboardUserData = nullptr;
        keyDownCallback = nullptr;
        keyUpCallback = nullptr;
    }

    CMouseEventResult onMouseDown(CPoint& where, const CButtonState& buttons) override {
        if (mouseDownCallback && mouseUserData) {
            VSTGUIMouseEvent event = toMouseEvent(where, buttons);
            mouseDownCallback(mouseUserData, reinterpret_cast<VSTGUIView*>(this), event);
            return kMouseEventHandled;
        }
        return CView::onMouseDown(where, buttons);
    }

    CMouseEventResult onMouseUp(CPoint& where, const CButtonState& buttons) override {
        if (mouseUpCallback && mouseUserData) {
            VSTGUIMouseEvent event = toMouseEvent(where, buttons);
            mouseUpCallback(mouseUserData, reinterpret_cast<VSTGUIView*>(this), event);
            return kMouseEventHandled;
        }
        return CView::onMouseUp(where, buttons);
    }

    CMouseEventResult onMouseMoved(CPoint& where, const CButtonState& buttons) override {
        // Check if this is a drag (button is pressed)
        if (buttons.isLeftButton() || buttons.isRightButton() || buttons.isMiddleButton()) {
            if (mouseDraggedCallback && mouseUserData) {
                VSTGUIMouseEvent event = toMouseEvent(where, buttons);
                mouseDraggedCallback(mouseUserData, reinterpret_cast<VSTGUIView*>(this), event);
                return kMouseEventHandled;
            }
        } else {
            // Regular mouse move (no button pressed)
            if (mouseMovedCallback && mouseUserData) {
                VSTGUIMouseEvent event = toMouseEvent(where, buttons);
                mouseMovedCallback(mouseUserData, reinterpret_cast<VSTGUIView*>(this), event);
                return kMouseEventHandled;
            }
        }
        return CView::onMouseMoved(where, buttons);
    }

    int32_t onKeyDown(VstKeyCode& keyCode) override {
        if (keyDownCallback && keyboardUserData) {
            VSTGUIKeyboardEvent event = toKeyboardEvent(keyCode);
            keyDownCallback(keyboardUserData, reinterpret_cast<VSTGUIView*>(this), event);
            return 1;
        }
        return CView::onKeyDown(keyCode);
    }

    int32_t onKeyUp(VstKeyCode& keyCode) override {
        if (keyUpCallback && keyboardUserData) {
            VSTGUIKeyboardEvent event = toKeyboardEvent(keyCode);
            keyUpCallback(keyboardUserData, reinterpret_cast<VSTGUIView*>(this), event);
            return 1;
        }
        return CView::onKeyUp(keyCode);
    }

private:
    void* mouseUserData = nullptr;
    VSTGUIMouseDownCallback mouseDownCallback = nullptr;
    VSTGUIMouseUpCallback mouseUpCallback = nullptr;
    VSTGUIMouseMovedCallback mouseMovedCallback = nullptr;
    VSTGUIMouseDraggedCallback mouseDraggedCallback = nullptr;

    void* keyboardUserData = nullptr;
    VSTGUIKeyDownCallback keyDownCallback = nullptr;
    VSTGUIKeyUpCallback keyUpCallback = nullptr;
};

extern "C" {

// Frame functions
VSTGUIFrame* vstgui_frame_new(VSTGUIRect rect, void* system_window) {
    CRect cRect = toCRect(rect);
    CFrame* frame = new CFrame(cRect, nullptr);
    return reinterpret_cast<VSTGUIFrame*>(frame);
}

void vstgui_frame_free(VSTGUIFrame* frame) {
    if (frame) {
        CFrame* cFrame = reinterpret_cast<CFrame*>(frame);
        cFrame->forget();
    }
}

int vstgui_frame_open(VSTGUIFrame* frame, void* parent_window) {
    if (!frame) return 0;
    CFrame* cFrame = reinterpret_cast<CFrame*>(frame);
    return cFrame->open(parent_window) ? 1 : 0;
}

void vstgui_frame_close(VSTGUIFrame* frame) {
    if (frame) {
        CFrame* cFrame = reinterpret_cast<CFrame*>(frame);
        cFrame->close();
    }
}

void vstgui_frame_set_size(VSTGUIFrame* frame, double width, double height) {
    if (frame) {
        CFrame* cFrame = reinterpret_cast<CFrame*>(frame);
        CRect rect = cFrame->getViewSize();
        rect.setWidth(width);
        rect.setHeight(height);
        cFrame->setSize(rect.getWidth(), rect.getHeight());
    }
}

VSTGUIRect vstgui_frame_get_size(VSTGUIFrame* frame) {
    if (frame) {
        CFrame* cFrame = reinterpret_cast<CFrame*>(frame);
        return fromCRect(cFrame->getViewSize());
    }
    return VSTGUIRect{0, 0, 0, 0};
}

void vstgui_frame_set_zoom(VSTGUIFrame* frame, double factor) {
    if (frame) {
        CFrame* cFrame = reinterpret_cast<CFrame*>(frame);
        cFrame->setZoom(factor);
    }
}

double vstgui_frame_get_zoom(VSTGUIFrame* frame) {
    if (frame) {
        CFrame* cFrame = reinterpret_cast<CFrame*>(frame);
        return cFrame->getZoom();
    }
    return 1.0;
}

void vstgui_frame_add_view(VSTGUIFrame* frame, VSTGUIView* view) {
    if (frame && view) {
        CFrame* cFrame = reinterpret_cast<CFrame*>(frame);
        CView* cView = reinterpret_cast<CView*>(view);
        cFrame->addView(cView);
    }
}

void vstgui_frame_remove_view(VSTGUIFrame* frame, VSTGUIView* view) {
    if (frame && view) {
        CFrame* cFrame = reinterpret_cast<CFrame*>(frame);
        CView* cView = reinterpret_cast<CView*>(view);
        cFrame->removeView(cView);
    }
}

void vstgui_frame_invalid(VSTGUIFrame* frame) {
    if (frame) {
        CFrame* cFrame = reinterpret_cast<CFrame*>(frame);
        cFrame->invalid();
    }
}

void vstgui_frame_invalid_rect(VSTGUIFrame* frame, VSTGUIRect rect) {
    if (frame) {
        CFrame* cFrame = reinterpret_cast<CFrame*>(frame);
        cFrame->invalidRect(toCRect(rect));
    }
}

// View functions
VSTGUIView* vstgui_view_new(VSTGUIRect rect) {
    CView* view = new CView(toCRect(rect));
    return reinterpret_cast<VSTGUIView*>(view);
}

void vstgui_view_free(VSTGUIView* view) {
    if (view) {
        CView* cView = reinterpret_cast<CView*>(view);
        cView->forget();
    }
}

void vstgui_view_set_size(VSTGUIView* view, VSTGUIRect rect) {
    if (view) {
        CView* cView = reinterpret_cast<CView*>(view);
        cView->setViewSize(toCRect(rect));
    }
}

VSTGUIRect vstgui_view_get_size(VSTGUIView* view) {
    if (view) {
        CView* cView = reinterpret_cast<CView*>(view);
        return fromCRect(cView->getViewSize());
    }
    return VSTGUIRect{0, 0, 0, 0};
}

void vstgui_view_set_visible(VSTGUIView* view, int visible) {
    if (view) {
        CView* cView = reinterpret_cast<CView*>(view);
        cView->setVisible(visible != 0);
    }
}

int vstgui_view_is_visible(VSTGUIView* view) {
    if (view) {
        CView* cView = reinterpret_cast<CView*>(view);
        return cView->isVisible() ? 1 : 0;
    }
    return 0;
}

void vstgui_view_set_mouse_enabled(VSTGUIView* view, int enabled) {
    if (view) {
        CView* cView = reinterpret_cast<CView*>(view);
        cView->setMouseEnabled(enabled != 0);
    }
}

int vstgui_view_is_mouse_enabled(VSTGUIView* view) {
    if (view) {
        CView* cView = reinterpret_cast<CView*>(view);
        return cView->getMouseEnabled() ? 1 : 0;
    }
    return 0;
}

void vstgui_view_invalid(VSTGUIView* view) {
    if (view) {
        CView* cView = reinterpret_cast<CView*>(view);
        cView->invalid();
    }
}

void vstgui_view_add_ref(VSTGUIView* view) {
    if (view) {
        CView* cView = reinterpret_cast<CView*>(view);
        cView->remember();
    }
}

void vstgui_view_release(VSTGUIView* view) {
    if (view) {
        CView* cView = reinterpret_cast<CView*>(view);
        cView->forget();
    }
}

// Control functions
// Note: CControl is abstract, so we can't create instances directly.
// This function is provided for completeness but should not be used.
// Instead, use specific control types (sliders, buttons, etc.)
VSTGUIControl* vstgui_control_new(VSTGUIRect rect) {
    // Return nullptr since CControl is abstract
    return nullptr;
}

void vstgui_control_free(VSTGUIControl* control) {
    if (control) {
        CControl* cControl = reinterpret_cast<CControl*>(control);
        cControl->forget();
    }
}

void vstgui_control_set_value(VSTGUIControl* control, float value) {
    if (control) {
        CControl* cControl = reinterpret_cast<CControl*>(control);
        cControl->setValue(value);
    }
}

float vstgui_control_get_value(VSTGUIControl* control) {
    if (control) {
        CControl* cControl = reinterpret_cast<CControl*>(control);
        return cControl->getValue();
    }
    return 0.0f;
}

void vstgui_control_set_default_value(VSTGUIControl* control, float value) {
    if (control) {
        CControl* cControl = reinterpret_cast<CControl*>(control);
        cControl->setDefaultValue(value);
    }
}

float vstgui_control_get_default_value(VSTGUIControl* control) {
    if (control) {
        CControl* cControl = reinterpret_cast<CControl*>(control);
        return cControl->getDefaultValue();
    }
    return 0.0f;
}

void vstgui_control_set_min(VSTGUIControl* control, float min) {
    if (control) {
        CControl* cControl = reinterpret_cast<CControl*>(control);
        cControl->setMin(min);
    }
}

float vstgui_control_get_min(VSTGUIControl* control) {
    if (control) {
        CControl* cControl = reinterpret_cast<CControl*>(control);
        return cControl->getMin();
    }
    return 0.0f;
}

void vstgui_control_set_max(VSTGUIControl* control, float max) {
    if (control) {
        CControl* cControl = reinterpret_cast<CControl*>(control);
        cControl->setMax(max);
    }
}

float vstgui_control_get_max(VSTGUIControl* control) {
    if (control) {
        CControl* cControl = reinterpret_cast<CControl*>(control);
        return cControl->getMax();
    }
    return 0.0f;
}

VSTGUIView* vstgui_control_as_view(VSTGUIControl* control) {
    return reinterpret_cast<VSTGUIView*>(control);
}

void vstgui_control_set_listener(
    VSTGUIControl* control,
    void* user_data,
    VSTGUIControlValueChangedCallback value_changed,
    VSTGUIControlBeginEditCallback begin_edit,
    VSTGUIControlEndEditCallback end_edit
) {
    if (control) {
        CControl* cControl = reinterpret_cast<CControl*>(control);
        auto* listener = new RustControlListener(user_data, value_changed, begin_edit, end_edit);
        cControl->setListener(listener);
    }
}

// Bitmap functions
VSTGUIBitmap* vstgui_bitmap_new(const char* path) {
    if (!path) return nullptr;
    CBitmap* bitmap = new CBitmap(path);
    return reinterpret_cast<VSTGUIBitmap*>(bitmap);
}

void vstgui_bitmap_free(VSTGUIBitmap* bitmap) {
    if (bitmap) {
        CBitmap* cBitmap = reinterpret_cast<CBitmap*>(bitmap);
        cBitmap->forget();
    }
}

void vstgui_bitmap_add_ref(VSTGUIBitmap* bitmap) {
    if (bitmap) {
        CBitmap* cBitmap = reinterpret_cast<CBitmap*>(bitmap);
        cBitmap->remember();
    }
}

void vstgui_bitmap_release(VSTGUIBitmap* bitmap) {
    if (bitmap) {
        CBitmap* cBitmap = reinterpret_cast<CBitmap*>(bitmap);
        cBitmap->forget();
    }
}

// Font functions
VSTGUIFontDesc* vstgui_font_new(const char* name, double size, int style) {
    if (!name) return nullptr;
    CFontDesc* font = new CFontDesc(name, size, style);
    return reinterpret_cast<VSTGUIFontDesc*>(font);
}

void vstgui_font_free(VSTGUIFontDesc* font) {
    if (font) {
        CFontDesc* cFont = reinterpret_cast<CFontDesc*>(font);
        cFont->forget();
    }
}

void vstgui_font_add_ref(VSTGUIFontDesc* font) {
    if (font) {
        CFontDesc* cFont = reinterpret_cast<CFontDesc*>(font);
        cFont->remember();
    }
}

void vstgui_font_release(VSTGUIFontDesc* font) {
    if (font) {
        CFontDesc* cFont = reinterpret_cast<CFontDesc*>(font);
        cFont->forget();
    }
}

// Draw context functions
void vstgui_draw_line(VSTGUIDrawContext* context, VSTGUIPoint start, VSTGUIPoint end) {
    if (context) {
        CDrawContext* ctx = reinterpret_cast<CDrawContext*>(context);
        ctx->drawLine(toCPoint(start), toCPoint(end));
    }
}

void vstgui_draw_rect(VSTGUIDrawContext* context, VSTGUIRect rect) {
    if (context) {
        CDrawContext* ctx = reinterpret_cast<CDrawContext*>(context);
        ctx->drawRect(toCRect(rect));
    }
}

void vstgui_fill_rect(VSTGUIDrawContext* context, VSTGUIRect rect) {
    if (context) {
        CDrawContext* ctx = reinterpret_cast<CDrawContext*>(context);
        ctx->drawRect(toCRect(rect), kDrawFilled);
    }
}

void vstgui_draw_ellipse(VSTGUIDrawContext* context, VSTGUIRect rect) {
    if (context) {
        CDrawContext* ctx = reinterpret_cast<CDrawContext*>(context);
        ctx->drawEllipse(toCRect(rect));
    }
}

void vstgui_fill_ellipse(VSTGUIDrawContext* context, VSTGUIRect rect) {
    if (context) {
        CDrawContext* ctx = reinterpret_cast<CDrawContext*>(context);
        ctx->drawEllipse(toCRect(rect), kDrawFilled);
    }
}

void vstgui_draw_set_color(VSTGUIDrawContext* context, VSTGUIColor color) {
    if (context) {
        CDrawContext* ctx = reinterpret_cast<CDrawContext*>(context);
        ctx->setFrameColor(toCColor(color));
        ctx->setFillColor(toCColor(color));
    }
}

void vstgui_draw_set_line_width(VSTGUIDrawContext* context, double width) {
    if (context) {
        CDrawContext* ctx = reinterpret_cast<CDrawContext*>(context);
        ctx->setLineWidth(width);
    }
}

// View event listener functions
void vstgui_view_set_mouse_callbacks(
    VSTGUIView* view,
    void* user_data,
    VSTGUIMouseDownCallback mouse_down,
    VSTGUIMouseUpCallback mouse_up,
    VSTGUIMouseMovedCallback mouse_moved,
    VSTGUIMouseDraggedCallback mouse_dragged
) {
    if (view) {
        // Try to cast to RustEventView
        RustEventView* eventView = dynamic_cast<RustEventView*>(reinterpret_cast<CView*>(view));
        if (eventView) {
            eventView->setMouseCallbacks(user_data, mouse_down, mouse_up, mouse_moved, mouse_dragged);
        }
    }
}

void vstgui_view_set_keyboard_callbacks(
    VSTGUIView* view,
    void* user_data,
    VSTGUIKeyDownCallback key_down,
    VSTGUIKeyUpCallback key_up
) {
    if (view) {
        // Try to cast to RustEventView
        RustEventView* eventView = dynamic_cast<RustEventView*>(reinterpret_cast<CView*>(view));
        if (eventView) {
            eventView->setKeyboardCallbacks(user_data, key_down, key_up);
        }
    }
}

void vstgui_view_clear_callbacks(VSTGUIView* view) {
    if (view) {
        // Try to cast to RustEventView
        RustEventView* eventView = dynamic_cast<RustEventView*>(reinterpret_cast<CView*>(view));
        if (eventView) {
            eventView->clearCallbacks();
        }
    }
}

// Custom view functions
VSTGUIView* vstgui_custom_view_new(VSTGUIRect rect, void* user_data, VSTGUICustomDrawCallback draw_callback) {
    RustCustomView* view = new RustCustomView(toCRect(rect), user_data, draw_callback);
    return reinterpret_cast<VSTGUIView*>(view);
}

void vstgui_custom_view_set_draw_callback(VSTGUIView* view, void* user_data, VSTGUICustomDrawCallback draw_callback) {
    if (view) {
        // Try to cast to RustCustomView
        RustCustomView* customView = dynamic_cast<RustCustomView*>(reinterpret_cast<CView*>(view));
        if (customView) {
            customView->setDrawCallback(user_data, draw_callback);
        }
    }
}

} // extern "C"
