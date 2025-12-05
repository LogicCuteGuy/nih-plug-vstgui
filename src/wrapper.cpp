#include "wrapper.h"
#include "vstgui/vstgui.h"
#include "vstgui/lib/cframe.h"
#include "vstgui/lib/cview.h"
#include "vstgui/lib/controls/ccontrol.h"
#include "vstgui/lib/cbitmap.h"
#include "vstgui/lib/cfont.h"
#include "vstgui/lib/cdrawcontext.h"
#include "vstgui/lib/platform/iplatformframe.h"
#include "vstgui/lib/platform/iplatformframecallback.h"
#include "vstgui/lib/platform/platformfactory.h"
#include "vstgui/uidescription/uidescription.h"
#include "vstgui/uidescription/icontroller.h"
#include "vstgui/uidescription/uicontentprovider.h"
#include "vstgui/uidescription/cstream.h"
#include <memory>
#include <unordered_map>

#if WINDOWS
#include <Windows.h>
#endif
#include <atomic>

using namespace VSTGUI;
// Ensure VSTGUI platform is initialized once per process before using any platform APIs
static std::atomic<bool> gVstguiPlatformInitialized{false};

static void ensureVstguiPlatformInitialized() {
    bool expected = false;
    if (gVstguiPlatformInitialized.compare_exchange_strong(expected, true)) {
#if WINDOWS
    HINSTANCE hInstance = GetModuleHandleW(nullptr);
    VSTGUI::initPlatform(hInstance);
#elif MAC
    VSTGUI::initPlatform(nullptr);
#else
    VSTGUI::initPlatform(nullptr);
#endif
    fprintf(stderr, "[VSTGUI] initPlatform: initialized platform factory\n");
    fflush(stderr);
    }
}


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
        : CView(size), userData(userData), drawCallback(drawCallback),
          mouseUserData(nullptr), mouseDownCallback(nullptr), 
          mouseUpCallback(nullptr), mouseMovedCallback(nullptr) {
        fprintf(stderr, "[VSTGUI] RustCustomView constructor: userData=%p, drawCallback=%p\n", userData, (void*)drawCallback);
        fflush(stderr);
        // Enable mouse by default for interactive views
        setMouseEnabled(true);
    }

    void setDrawCallback(void* userData, VSTGUICustomDrawCallback drawCallback) {
        this->userData = userData;
        this->drawCallback = drawCallback;
    }

    void setMouseCallbacks(void* userData, VSTGUIMouseDownCallback mouseDown,
                           VSTGUIMouseUpCallback mouseUp, VSTGUIMouseMovedCallback mouseMoved) {
        this->mouseUserData = userData;
        this->mouseDownCallback = mouseDown;
        this->mouseUpCallback = mouseUp;
        this->mouseMovedCallback = mouseMoved;
        fprintf(stderr, "[VSTGUI] RustCustomView::setMouseCallbacks: userData=%p, down=%p, up=%p, moved=%p\n",
                userData, (void*)mouseDown, (void*)mouseUp, (void*)mouseMoved);
        fflush(stderr);
    }

    void draw(CDrawContext* context) override {
        fprintf(stderr, "[VSTGUI] RustCustomView::draw called, userData=%p, drawCallback=%p\n", userData, (void*)drawCallback);
        fflush(stderr);
        if (drawCallback && userData && context) {
            const CRect& rect = getViewSize();
            drawCallback(userData, reinterpret_cast<VSTGUIDrawContext*>(context),
                        rect.left, rect.top, rect.right, rect.bottom);
        }
        CView::draw(context);
    }

    // Override mouse event handlers to call Rust callbacks
    CMouseEventResult onMouseDown(CPoint& where, const CButtonState& buttons) override {
        fprintf(stderr, "[VSTGUI] RustCustomView::onMouseDown at (%.1f, %.1f)\n", where.x, where.y);
        fflush(stderr);
        if (mouseDownCallback && mouseUserData) {
            int handled = mouseDownCallback(mouseUserData, where.x, where.y);
            if (handled) {
                return kMouseEventHandled;
            }
        }
        return kMouseEventNotHandled;
    }

    CMouseEventResult onMouseUp(CPoint& where, const CButtonState& buttons) override {
        fprintf(stderr, "[VSTGUI] RustCustomView::onMouseUp at (%.1f, %.1f)\n", where.x, where.y);
        fflush(stderr);
        if (mouseUpCallback && mouseUserData) {
            int handled = mouseUpCallback(mouseUserData, where.x, where.y);
            if (handled) {
                return kMouseEventHandled;
            }
        }
        return kMouseEventNotHandled;
    }

    CMouseEventResult onMouseMoved(CPoint& where, const CButtonState& buttons) override {
        int isDragging = buttons.isLeftButton() || buttons.isRightButton() || buttons.isMiddleButton() ? 1 : 0;
        if (isDragging) {
            fprintf(stderr, "[VSTGUI] RustCustomView::onMouseMoved (drag) at (%.1f, %.1f)\n", where.x, where.y);
            fflush(stderr);
        }
        if (mouseMovedCallback && mouseUserData) {
            int handled = mouseMovedCallback(mouseUserData, where.x, where.y, isDragging);
            if (handled) {
                // Invalidate the view to trigger a redraw when the handler modifies state
                this->invalid();
                return kMouseEventHandled;
            }
        }
        return kMouseEventNotHandled;
    }

private:
    void* userData = nullptr;
    VSTGUICustomDrawCallback drawCallback = nullptr;
    void* mouseUserData = nullptr;
    VSTGUIMouseDownCallback mouseDownCallback = nullptr;
    VSTGUIMouseUpCallback mouseUpCallback = nullptr;
    VSTGUIMouseMovedCallback mouseMovedCallback = nullptr;
};

// Custom view that bridges mouse and keyboard events to Rust callbacks
// NOTE: This class is currently unused - RustCustomView handles both drawing and events
/* COMMENTED OUT - using RustCustomView instead
class RustEventView : public CView {
public:
    RustEventView(const CRect& size) : CView(size) {}

    // Add logging to mouse event handlers
    CMouseEventResult onMouseDown(CPoint& where, const CButtonState& buttons) override {
        fprintf(stderr, "[VSTGUI] RustEventView::onMouseDown called\n");
        fflush(stderr);
        if (mouseDownCallback && mouseUserData) {
            VSTGUIMouseEvent event = toMouseEvent(where, buttons);
            mouseDownCallback(mouseUserData, reinterpret_cast<VSTGUIView*>(this), event);
            return kMouseEventHandled;
        }
        return CView::onMouseDown(where, buttons);
    }

    CMouseEventResult onMouseUp(CPoint& where, const CButtonState& buttons) override {
        fprintf(stderr, "[VSTGUI] RustEventView::onMouseUp called\n");
        fflush(stderr);
        if (mouseUpCallback && mouseUserData) {
            VSTGUIMouseEvent event = toMouseEvent(where, buttons);
            mouseUpCallback(mouseUserData, reinterpret_cast<VSTGUIView*>(this), event);
            return kMouseEventHandled;
        }
        return CView::onMouseUp(where, buttons);
    }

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
END OF COMMENTED OUT RustEventView */

extern "C" {

// Platform initialization
void vstgui_init() {
    // VSTGUI handles platform initialization internally when frames are created
    // On Windows, Win32Frame::initWindowClass() calls OleInitialize()
    // On macOS, platform factory handles Cocoa initialization  
    // On Linux, X11 initialization is handled by the platform factory
    // 
    // We keep this function as a no-op for now but it could be used for
    // pre-initialization in the future if needed
}

void vstgui_exit() {
    // Cleanup is handled by VSTGUI's reference counting
    // Win32Frame::destroyWindowClass() calls OleUninitialize()
}

// Minimal VSTGUIEditorInterface implementation for plugin use
class PluginEditorInterface : public VSTGUIEditorInterface {
public:
    // These methods provide default implementations for plugin operation
    void doIdleStuff() override {}
    int32_t getKnobMode() const override { return kCircularMode; } // Default circular knob mode
    void beginEdit(int32_t index) override {}
    void endEdit(int32_t index) override {}
    bool beforeSizeChange(const CRect& newSize, const CRect& oldSize) override { return true; }
};

// Global editor interface instance - VSTGUI requires this to not be null
static PluginEditorInterface gEditorInterface;

// Frame functions
VSTGUIFrame* vstgui_frame_new(VSTGUIRect rect, void* system_window) {
    // Initialize VSTGUI platform factory on first use
    ensureVstguiPlatformInitialized();
    CRect cRect = toCRect(rect);
    fprintf(stderr, "[VSTGUI] vstgui_frame_new: creating frame with size %.0fx%.0f\n", 
            cRect.getWidth(), cRect.getHeight());
    fflush(stderr);
    // Pass a valid editor interface to prevent crashes
    CFrame* frame = new CFrame(cRect, &gEditorInterface);
    fprintf(stderr, "[VSTGUI] vstgui_frame_new: frame created %p\n", frame);
    fflush(stderr);
    return reinterpret_cast<VSTGUIFrame*>(frame);
}

void vstgui_frame_free(VSTGUIFrame* frame) {
    if (frame) {
        fprintf(stderr, "[VSTGUI] vstgui_frame_free: releasing frame %p\n", frame);
        fflush(stderr);
        CFrame* cFrame = reinterpret_cast<CFrame*>(frame);
        cFrame->forget();
        fprintf(stderr, "[VSTGUI] vstgui_frame_free: frame released\n");
        fflush(stderr);
    }
}

int vstgui_frame_open(VSTGUIFrame* frame, void* parent_window) {
    if (!frame) {
        fprintf(stderr, "[VSTGUI] vstgui_frame_open: frame is null\n");
        fflush(stderr);
        return 0;
    }
    
    CFrame* cFrame = reinterpret_cast<CFrame*>(frame);
    
    fprintf(stderr, "[VSTGUI] vstgui_frame_open: parent_window=%p\n", parent_window);
    fflush(stderr);
    
    // Validate parent window on Windows
    #if WINDOWS
        if (parent_window) {
            HWND hwnd = static_cast<HWND>(parent_window);
            if (!IsWindow(hwnd)) {
                fprintf(stderr, "[VSTGUI] vstgui_frame_open: ERROR - parent_window is not a valid HWND\n");
                fflush(stderr);
                return 0;
            }
            fprintf(stderr, "[VSTGUI] vstgui_frame_open: parent HWND is valid\n");
            fflush(stderr);
        } else {
            fprintf(stderr, "[VSTGUI] vstgui_frame_open: WARNING - parent_window is null\n");
            fflush(stderr);
        }
        // Use kHWND for plugin windows (embedded as child windows in the DAW)
        // kHWNDTopLevel is for standalone windows and causes crashes when used with plugins
        PlatformType platformType = PlatformType::kHWND;
    #elif MAC
        PlatformType platformType = PlatformType::kNSView;
    #else
        PlatformType platformType = PlatformType::kX11EmbedWindowID;
    #endif
    
    fprintf(stderr, "[VSTGUI] vstgui_frame_open: calling CFrame::open()...\n");
    fflush(stderr);
    
    bool opened = cFrame->open(parent_window, platformType);
    
    fprintf(stderr, "[VSTGUI] vstgui_frame_open: open result=%d\n", opened ? 1 : 0);
    fflush(stderr);
    
    return opened ? 1 : 0;
}

void vstgui_frame_close(VSTGUIFrame* frame) {
    if (frame) {
        fprintf(stderr, "[VSTGUI] vstgui_frame_close: closing frame %p\n", frame);
        fflush(stderr);
        CFrame* cFrame = reinterpret_cast<CFrame*>(frame);
        cFrame->close();
        fprintf(stderr, "[VSTGUI] vstgui_frame_close: frame closed\n");
        fflush(stderr);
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
    fprintf(stderr, "[VSTGUI] vstgui_frame_add_view: frame=%p, view=%p\n", frame, view);
    fflush(stderr);
    if (frame && view) {
        CFrame* cFrame = reinterpret_cast<CFrame*>(frame);
        CView* cView = reinterpret_cast<CView*>(view);
        fprintf(stderr, "[VSTGUI] vstgui_frame_add_view: calling CFrame::addView...\n");
        fflush(stderr);
        cFrame->addView(cView);
        fprintf(stderr, "[VSTGUI] vstgui_frame_add_view: CFrame::addView returned\n");
        fflush(stderr);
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
    fprintf(stderr, "[VSTGUI] vstgui_view_set_mouse_enabled: view=%p, enabled=%d\n", view, enabled);
    fflush(stderr);
    if (view) {
        CView* cView = reinterpret_cast<CView*>(view);
        cView->setMouseEnabled(enabled != 0);
        fprintf(stderr, "[VSTGUI] vstgui_view_set_mouse_enabled: mouse enabled set to %d\n", enabled);
        fflush(stderr);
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
/* COMMENTED OUT - these were for the old RustEventView class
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
END OF COMMENTED OUT old callback functions */

// Custom view functions
VSTGUIView* vstgui_custom_view_new(VSTGUIRect rect, void* user_data, VSTGUICustomDrawCallback draw_callback) {
    fprintf(stderr, "[VSTGUI] vstgui_custom_view_new: user_data=%p, draw_callback=%p\n", user_data, (void*)draw_callback);
    fflush(stderr);
    RustCustomView* view = new RustCustomView(toCRect(rect), user_data, draw_callback);
    fprintf(stderr, "[VSTGUI] vstgui_custom_view_new: created view=%p\n", (void*)view);
    fflush(stderr);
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

void vstgui_custom_view_set_mouse_callbacks(VSTGUIView* view, void* user_data,
                                             VSTGUIMouseDownCallback mouse_down,
                                             VSTGUIMouseUpCallback mouse_up,
                                             VSTGUIMouseMovedCallback mouse_moved) {
    fprintf(stderr, "[VSTGUI] vstgui_custom_view_set_mouse_callbacks: view=%p, user_data=%p\n", view, user_data);
    fflush(stderr);
    if (view) {
        RustCustomView* customView = dynamic_cast<RustCustomView*>(reinterpret_cast<CView*>(view));
        if (customView) {
            customView->setMouseCallbacks(user_data, mouse_down, mouse_up, mouse_moved);
            fprintf(stderr, "[VSTGUI] vstgui_custom_view_set_mouse_callbacks: callbacks set successfully\n");
            fflush(stderr);
        } else {
            fprintf(stderr, "[VSTGUI] vstgui_custom_view_set_mouse_callbacks: failed to cast to RustCustomView\n");
            fflush(stderr);
        }
    }
}

    void vstgui_view_request_focus(VSTGUIView* view) {
        fprintf(stderr, "[VSTGUI] vstgui_view_request_focus: view=%p\n", view);
        fflush(stderr);
        if (view) {
            CView* v = reinterpret_cast<CView*>(view);
            v->takeFocus();
            fprintf(stderr, "[VSTGUI] vstgui_view_request_focus: focus requested\n");
            fflush(stderr);
        }
    }

// UIDescription Controller - bridges to Rust callbacks
class RustUIDescriptionController : public IController, public ReferenceCounted<int32_t> {
public:
    RustUIDescriptionController(void* userData, VSTGUIUIDescriptionControllerCallback callback)
        : userData(userData), callback(callback) {}

    // IController implementation
    CView* verifyView(CView* view, const UIAttributes& attributes, const IUIDescription* description) override {
        // Optional: add custom verification logic here
        return view;
    }

    void valueChanged(CControl* pControl) override {
        if (callback && userData && pControl && pControl->getTag() > 0) {
            callback(userData, nullptr, pControl->getValue());
        }
    }

    void controlTagWillChange(CControl* control) override {
        // Called before tag changes
    }

    void controlTagDidChange(CControl* control) override {
        // Called after tag changes
    }

private:
    void* userData;
    VSTGUIUIDescriptionControllerCallback callback;
};

// UIDescription wrapper structure
struct RustUIDescription {
    SharedPointer<UIDescription> uiDesc;
    SharedPointer<RustUIDescriptionController> controller;
    SharedPointer<MemoryContentProvider> provider;  // Keep memory provider alive during parse()
    std::unordered_map<std::string, SharedPointer<CView>> createdViews;
    
    ~RustUIDescription() {
        createdViews.clear();
        controller = nullptr;
        provider = nullptr;
        uiDesc = nullptr;
    }
};

// Helper function to recursively find control by tag
static CControl* findControlByTag(CView* parent, int tag) {
    if (!parent) return nullptr;
    
    // Check if this view itself is the control we're looking for
    if (auto ctrl = dynamic_cast<CControl*>(parent)) {
        if (ctrl->getTag() == tag) {
            return ctrl;
        }
    }
    
    // If parent is a container, search its children using public API
    if (auto container = parent->asViewContainer()) {
        uint32_t numChildren = container->getNbViews();
        for (uint32_t i = 0; i < numChildren; ++i) {
            CView* child = container->getView(i);
            if (auto found = findControlByTag(child, tag)) {
                return found;
            }
        }
    }
    return nullptr;
}

// UIDescription functions
VSTGUIUIDescription* vstgui_uidescription_new(const char* xml_path, void* user_data) {
    fprintf(stderr, "[VSTGUI] vstgui_uidescription_new: path=%s, user_data=%p\n", xml_path, user_data);
    fflush(stderr);
    
    if (!xml_path) {
        fprintf(stderr, "[VSTGUI] vstgui_uidescription_new: xml_path is null\n");
        fflush(stderr);
        return nullptr;
    }

    ensureVstguiPlatformInitialized();

    // Debug: Check if file exists and can be opened
    FILE* testFile = fopen(xml_path, "r");
    if (testFile) {
        fseek(testFile, 0, SEEK_END);
        long fileSize = ftell(testFile);
        fprintf(stderr, "[VSTGUI] XML file exists, size: %ld bytes\n", fileSize);
        fclose(testFile);
    } else {
        fprintf(stderr, "[VSTGUI] WARNING: Cannot open XML file at: %s\n", xml_path);
    }
    fflush(stderr);

    try {
        RustUIDescription* wrapper = new RustUIDescription();
        
        // Create the UIDescription from the XML file
        wrapper->uiDesc = owned(new UIDescription(xml_path));
        if (!wrapper->uiDesc) {
            fprintf(stderr, "[VSTGUI] vstgui_uidescription_new: failed to create UIDescription\n");
            fflush(stderr);
            delete wrapper;
            return nullptr;
        }
        
        // Debug: Check what was loaded
        std::list<const std::string*> checkTemplates;
        wrapper->uiDesc->collectTemplateViewNames(checkTemplates);
        fprintf(stderr, "[VSTGUI] UIDescription created with %zu templates\n", checkTemplates.size());
        fflush(stderr);
        
        // Create and attach controller
        wrapper->controller = owned(new RustUIDescriptionController(user_data, nullptr));
        
        fprintf(stderr, "[VSTGUI] vstgui_uidescription_new: successfully created UIDescription at %p\n", 
                (void*)wrapper);
        fflush(stderr);
        
        return reinterpret_cast<VSTGUIUIDescription*>(wrapper);
    } catch (const std::exception& e) {
        fprintf(stderr, "[VSTGUI] vstgui_uidescription_new: exception: %s\n", e.what());
        fflush(stderr);
        return nullptr;
    } catch (...) {
        fprintf(stderr, "[VSTGUI] vstgui_uidescription_new: unknown exception\n");
        fflush(stderr);
        return nullptr;
    }
}


// Create UIDescription from XML data in memory
VSTGUIUIDescription* vstgui_uidescription_new_from_memory(const char* xml_data, size_t xml_data_len, void* user_data) {
    fprintf(stderr, "[VSTGUI] vstgui_uidescription_new_from_memory: xml_data_len=%zu, user_data=%p\n", xml_data_len, user_data);
    fflush(stderr);
    
    if (!xml_data || xml_data_len == 0) {
        fprintf(stderr, "[VSTGUI] vstgui_uidescription_new_from_memory: invalid data\n");
        fflush(stderr);
        return nullptr;
    }

    ensureVstguiPlatformInitialized();

    try {
        auto wrapper = new RustUIDescription();
        
        // Create a MemoryContentProvider that wraps the XML data
        fprintf(stderr, "[VSTGUI] Creating MemoryContentProvider with %zu bytes\n", xml_data_len);
        fflush(stderr);
        
        wrapper->provider = owned(new MemoryContentProvider(xml_data, (uint32_t)xml_data_len));
        if (!wrapper->provider) {
            fprintf(stderr, "[VSTGUI] Failed to create MemoryContentProvider\n");
            fflush(stderr);
            delete wrapper;
            return nullptr;
        }
        
        // Create UIDescription with the memory provider
        fprintf(stderr, "[VSTGUI] Creating UIDescription with MemoryContentProvider\n");
        fflush(stderr);
        
        wrapper->uiDesc = owned(new UIDescription(wrapper->provider.get()));
        if (!wrapper->uiDesc) {
            fprintf(stderr, "[VSTGUI] Failed to create UIDescription from memory provider\n");
            fflush(stderr);
            delete wrapper;
            return nullptr;
        }
        
        fprintf(stderr, "[VSTGUI] UIDescription created successfully\n");
        fflush(stderr);
        
        // Try to parse the UIDescription (JSON should work, XML crashes)
        fprintf(stderr, "[VSTGUI] Calling parse() to load JSON/XML data...\n");
        fflush(stderr);
        
        bool parse_result = false;
        try {
            parse_result = wrapper->uiDesc->parse();
            fprintf(stderr, "[VSTGUI] Parse completed, result: %d\n", (int)parse_result);
        } catch (const std::exception& e) {
            fprintf(stderr, "[VSTGUI] Parse threw exception: %s\n", e.what());
        } catch (...) {
            fprintf(stderr, "[VSTGUI] Parse threw unknown exception\n");
        }
        fflush(stderr);
        
        // Check templates
        std::list<const std::string*> templates;
        wrapper->uiDesc->collectTemplateViewNames(templates);
        fprintf(stderr, "[VSTGUI] UIDescription has %zu templates\n", templates.size());
        for (const auto* tpl : templates) {
            fprintf(stderr, "[VSTGUI]   - %s\n", tpl->c_str());
        }
        fflush(stderr);
        
        // Create and attach controller
        wrapper->controller = owned(new RustUIDescriptionController(user_data, nullptr));
        
        fprintf(stderr, "[VSTGUI] Successfully created UIDescription\n");
        fflush(stderr);
        
        return (VSTGUIUIDescription*)wrapper;
    } catch (const std::exception& e) {
        fprintf(stderr, "[VSTGUI] Exception in vstgui_uidescription_new_from_memory: %s\n", e.what());
        fflush(stderr);
        return nullptr;
    } catch (...) {
        fprintf(stderr, "[VSTGUI] Unknown exception in vstgui_uidescription_new_from_memory\n");
        fflush(stderr);
        return nullptr;
    }
}

void vstgui_uidescription_free(VSTGUIUIDescription* ui_desc) {
    fprintf(stderr, "[VSTGUI] vstgui_uidescription_free: ui_desc=%p\n", ui_desc);
    fflush(stderr);
    
    if (ui_desc) {
        auto* wrapper = reinterpret_cast<RustUIDescription*>(ui_desc);
        delete wrapper;
    }
}

VSTGUIView* vstgui_uidescription_create_view(
    VSTGUIUIDescription* ui_desc,
    const char* view_name,
    void* controller_user_data,
    VSTGUIUIDescriptionControllerCallback controller_callback
) {
    fprintf(stderr, "[VSTGUI] vstgui_uidescription_create_view: ui_desc=%p, view_name=%s, controller_user_data=%p\n",
            ui_desc, view_name, controller_user_data);
    fflush(stderr);
    
    if (!ui_desc || !view_name) {
        fprintf(stderr, "[VSTGUI] vstgui_uidescription_create_view: invalid arguments\n");
        fflush(stderr);
        return nullptr;
    }

    try {
        auto* wrapper = reinterpret_cast<RustUIDescription*>(ui_desc);
        if (!wrapper->uiDesc) {
            fprintf(stderr, "[VSTGUI] vstgui_uidescription_create_view: wrapper->uiDesc is null\n");
            fflush(stderr);
            return nullptr;
        }

        // Debug: List all available templates
        std::list<const std::string*> templateNames;
        wrapper->uiDesc->collectTemplateViewNames(templateNames);
        fprintf(stderr, "[VSTGUI] Available templates (%zu):\n", templateNames.size());
        for (auto* name : templateNames) {
            fprintf(stderr, "[VSTGUI]   - %s\n", name->c_str());
        }
        fflush(stderr);

        // Update controller if callback provided
        if (controller_callback) {
            wrapper->controller = owned(new RustUIDescriptionController(
                controller_user_data, controller_callback));
        }

        // Create the view from the template
        fprintf(stderr, "[VSTGUI] Attempting to create view '%s'...\n", view_name);
        fflush(stderr);
        CView* view = wrapper->uiDesc->createView(view_name, wrapper->controller.get());
        if (view) {
            // Store reference to keep it alive
            wrapper->createdViews[view_name] = view;
            fprintf(stderr, "[VSTGUI] vstgui_uidescription_create_view: created view %p\n", (void*)view);
            fflush(stderr);
            return reinterpret_cast<VSTGUIView*>(view);
        } else {
            fprintf(stderr, "[VSTGUI] vstgui_uidescription_create_view: failed to create view\n");
            fflush(stderr);
            return nullptr;
        }
    } catch (const std::exception& e) {
        fprintf(stderr, "[VSTGUI] vstgui_uidescription_create_view: exception: %s\n", e.what());
        fflush(stderr);
        return nullptr;
    } catch (...) {
        fprintf(stderr, "[VSTGUI] vstgui_uidescription_create_view: unknown exception\n");
        fflush(stderr);
        return nullptr;
    }
}

VSTGUIView* vstgui_uidescription_get_view(
    VSTGUIUIDescription* ui_desc,
    const char* view_name
) {
    fprintf(stderr, "[VSTGUI] vstgui_uidescription_get_view: ui_desc=%p, view_name=%s\n",
            ui_desc, view_name);
    fflush(stderr);
    
    if (!ui_desc || !view_name) {
        fprintf(stderr, "[VSTGUI] vstgui_uidescription_get_view: invalid arguments\n");
        fflush(stderr);
        return nullptr;
    }

    try {
        auto* wrapper = reinterpret_cast<RustUIDescription*>(ui_desc);
        auto it = wrapper->createdViews.find(view_name);
        if (it != wrapper->createdViews.end()) {
            CView* view = it->second;
            fprintf(stderr, "[VSTGUI] vstgui_uidescription_get_view: found view %p\n", (void*)view);
            fflush(stderr);
            return reinterpret_cast<VSTGUIView*>(view);
        }
    } catch (...) {
        fprintf(stderr, "[VSTGUI] vstgui_uidescription_get_view: exception\n");
        fflush(stderr);
    }
    
    fprintf(stderr, "[VSTGUI] vstgui_uidescription_get_view: view not found\n");
    fflush(stderr);
    return nullptr;
}

VSTGUIControl* vstgui_uidescription_find_control(
    VSTGUIUIDescription* ui_desc,
    const char* tag
) {
    fprintf(stderr, "[VSTGUI] vstgui_uidescription_find_control: ui_desc=%p, tag=%s\n",
            ui_desc, tag);
    fflush(stderr);
    
    if (!ui_desc || !tag) {
        fprintf(stderr, "[VSTGUI] vstgui_uidescription_find_control: invalid arguments\n");
        fflush(stderr);
        return nullptr;
    }

    try {
        int tagValue = std::stoi(tag);
        auto* wrapper = reinterpret_cast<RustUIDescription*>(ui_desc);
        
        // Search through all created views for a control with matching tag
        for (auto& viewPair : wrapper->createdViews) {
            CView* view = viewPair.second;
            if (view) {
                // Recursively search for control
                if (auto ctrl = findControlByTag(view, tagValue)) {
                    fprintf(stderr, "[VSTGUI] vstgui_uidescription_find_control: found control %p\n", (void*)ctrl);
                    fflush(stderr);
                    return reinterpret_cast<VSTGUIControl*>(ctrl);
                }
            }
        }
    } catch (...) {
        fprintf(stderr, "[VSTGUI] vstgui_uidescription_find_control: exception\n");
        fflush(stderr);
    }
    
    fprintf(stderr, "[VSTGUI] vstgui_uidescription_find_control: control not found\n");
    fflush(stderr);
    return nullptr;
}

int vstgui_uidescription_set_control_value(
    VSTGUIUIDescription* ui_desc,
    const char* tag,
    float value
) {
    fprintf(stderr, "[VSTGUI] vstgui_uidescription_set_control_value: ui_desc=%p, tag=%s, value=%f\n",
            ui_desc, tag, value);
    fflush(stderr);
    
    VSTGUIControl* ctrl = vstgui_uidescription_find_control(ui_desc, tag);
    if (ctrl) {
        vstgui_control_set_value(ctrl, value);
        return 1;
    }
    return 0;
}

float vstgui_uidescription_get_control_value(
    VSTGUIUIDescription* ui_desc,
    const char* tag
) {
    fprintf(stderr, "[VSTGUI] vstgui_uidescription_get_control_value: ui_desc=%p, tag=%s\n",
            ui_desc, tag);
    fflush(stderr);
    
    VSTGUIControl* ctrl = vstgui_uidescription_find_control(ui_desc, tag);
    if (ctrl) {
        return vstgui_control_get_value(ctrl);
    }
    return 0.0f;
}

} // extern "C"
