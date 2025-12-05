#pragma once

#ifdef __cplusplus
extern "C" {
#endif

// Opaque types for VSTGUI objects
typedef struct VSTGUIFrame VSTGUIFrame;
typedef struct VSTGUIView VSTGUIView;
typedef struct VSTGUIControl VSTGUIControl;
typedef struct VSTGUIBitmap VSTGUIBitmap;
typedef struct VSTGUIFontDesc VSTGUIFontDesc;
typedef struct VSTGUIDrawContext VSTGUIDrawContext;

// Rectangle structure
typedef struct {
    double left;
    double top;
    double right;
    double bottom;
} VSTGUIRect;

// Point structure
typedef struct {
    double x;
    double y;
} VSTGUIPoint;

// Color structure (RGBA)
typedef struct {
    unsigned char red;
    unsigned char green;
    unsigned char blue;
    unsigned char alpha;
} VSTGUIColor;

// Frame functions
VSTGUIFrame* vstgui_frame_new(VSTGUIRect rect, void* system_window);
void vstgui_frame_free(VSTGUIFrame* frame);
int vstgui_frame_open(VSTGUIFrame* frame, void* parent_window);
void vstgui_frame_close(VSTGUIFrame* frame);
void vstgui_frame_set_size(VSTGUIFrame* frame, double width, double height);
VSTGUIRect vstgui_frame_get_size(VSTGUIFrame* frame);
void vstgui_frame_set_zoom(VSTGUIFrame* frame, double factor);
double vstgui_frame_get_zoom(VSTGUIFrame* frame);
void vstgui_frame_add_view(VSTGUIFrame* frame, VSTGUIView* view);
void vstgui_frame_remove_view(VSTGUIFrame* frame, VSTGUIView* view);
void vstgui_frame_invalid(VSTGUIFrame* frame);
void vstgui_frame_invalid_rect(VSTGUIFrame* frame, VSTGUIRect rect);

// View functions
VSTGUIView* vstgui_view_new(VSTGUIRect rect);
void vstgui_view_free(VSTGUIView* view);
void vstgui_view_set_size(VSTGUIView* view, VSTGUIRect rect);
VSTGUIRect vstgui_view_get_size(VSTGUIView* view);
void vstgui_view_set_visible(VSTGUIView* view, int visible);
int vstgui_view_is_visible(VSTGUIView* view);
void vstgui_view_set_mouse_enabled(VSTGUIView* view, int enabled);
int vstgui_view_is_mouse_enabled(VSTGUIView* view);
void vstgui_view_invalid(VSTGUIView* view);
void vstgui_view_add_ref(VSTGUIView* view);
void vstgui_view_release(VSTGUIView* view);

// Control functions
VSTGUIControl* vstgui_control_new(VSTGUIRect rect);
void vstgui_control_free(VSTGUIControl* control);
void vstgui_control_set_value(VSTGUIControl* control, float value);
float vstgui_control_get_value(VSTGUIControl* control);
void vstgui_control_set_default_value(VSTGUIControl* control, float value);
float vstgui_control_get_default_value(VSTGUIControl* control);
void vstgui_control_set_min(VSTGUIControl* control, float min);
float vstgui_control_get_min(VSTGUIControl* control);
void vstgui_control_set_max(VSTGUIControl* control, float max);
float vstgui_control_get_max(VSTGUIControl* control);
VSTGUIView* vstgui_control_as_view(VSTGUIControl* control);

// Mouse button enumeration
typedef enum {
    VSTGUI_MOUSE_BUTTON_LEFT = 0,
    VSTGUI_MOUSE_BUTTON_RIGHT = 1,
    VSTGUI_MOUSE_BUTTON_MIDDLE = 2,
} VSTGUIMouseButton;

// Mouse event structure
typedef struct {
    VSTGUIPoint position;
    int buttons;  // Bitmask of pressed buttons
    int modifiers;  // Bitmask of modifier keys (shift, ctrl, alt, etc.)
} VSTGUIMouseEvent;

// Keyboard event structure
typedef struct {
    unsigned int key_code;
    unsigned int character;
    int modifiers;  // Bitmask of modifier keys
} VSTGUIKeyboardEvent;

// Callback types
typedef void (*VSTGUIControlValueChangedCallback)(void* user_data, VSTGUIControl* control);
typedef void (*VSTGUIControlBeginEditCallback)(void* user_data, VSTGUIControl* control);
typedef void (*VSTGUIControlEndEditCallback)(void* user_data, VSTGUIControl* control);

/* OLD EVENT CALLBACK SYSTEM - COMMENTED OUT
// Mouse event callbacks
typedef void (*VSTGUIMouseDownCallback)(void* user_data, VSTGUIView* view, VSTGUIMouseEvent event);
typedef void (*VSTGUIMouseUpCallback)(void* user_data, VSTGUIView* view, VSTGUIMouseEvent event);
typedef void (*VSTGUIMouseMovedCallback)(void* user_data, VSTGUIView* view, VSTGUIMouseEvent event);
typedef void (*VSTGUIMouseDraggedCallback)(void* user_data, VSTGUIView* view, VSTGUIMouseEvent event);

// Keyboard event callbacks
typedef void (*VSTGUIKeyDownCallback)(void* user_data, VSTGUIView* view, VSTGUIKeyboardEvent event);
typedef void (*VSTGUIKeyUpCallback)(void* user_data, VSTGUIView* view, VSTGUIKeyboardEvent event);

// Control listener functions
void vstgui_control_set_listener(
    VSTGUIControl* control,
    void* user_data,
    VSTGUIControlValueChangedCallback value_changed,
    VSTGUIControlBeginEditCallback begin_edit,
    VSTGUIControlEndEditCallback end_edit
);

// View event listener functions
void vstgui_view_set_mouse_callbacks(
    VSTGUIView* view,
    void* user_data,
    VSTGUIMouseDownCallback mouse_down,
    VSTGUIMouseUpCallback mouse_up,
    VSTGUIMouseMovedCallback mouse_moved,
    VSTGUIMouseDraggedCallback mouse_dragged
);

void vstgui_view_set_keyboard_callbacks(
    VSTGUIView* view,
    void* user_data,
    VSTGUIKeyDownCallback key_down,
    VSTGUIKeyUpCallback key_up
);

void vstgui_view_clear_callbacks(VSTGUIView* view);
END OF OLD COMMENTED OUT EVENT SYSTEM */

// Bitmap functions
VSTGUIBitmap* vstgui_bitmap_new(const char* path);
void vstgui_bitmap_free(VSTGUIBitmap* bitmap);
void vstgui_bitmap_add_ref(VSTGUIBitmap* bitmap);
void vstgui_bitmap_release(VSTGUIBitmap* bitmap);

// Font functions
VSTGUIFontDesc* vstgui_font_new(const char* name, double size, int style);
void vstgui_font_free(VSTGUIFontDesc* font);
void vstgui_font_add_ref(VSTGUIFontDesc* font);
void vstgui_font_release(VSTGUIFontDesc* font);

// Draw context functions (for custom drawing)
void vstgui_draw_line(VSTGUIDrawContext* context, VSTGUIPoint start, VSTGUIPoint end);
void vstgui_draw_rect(VSTGUIDrawContext* context, VSTGUIRect rect);
void vstgui_fill_rect(VSTGUIDrawContext* context, VSTGUIRect rect);
void vstgui_draw_ellipse(VSTGUIDrawContext* context, VSTGUIRect rect);
void vstgui_fill_ellipse(VSTGUIDrawContext* context, VSTGUIRect rect);
void vstgui_draw_set_color(VSTGUIDrawContext* context, VSTGUIColor color);
void vstgui_draw_set_line_width(VSTGUIDrawContext* context, double width);

// Custom view drawing callback
typedef void (*VSTGUICustomDrawCallback)(void* user_data, VSTGUIDrawContext* context, double left, double top, double right, double bottom);

// Custom view mouse event callbacks
typedef int (*VSTGUIMouseDownCallback)(void* user_data, double x, double y);
typedef int (*VSTGUIMouseUpCallback)(void* user_data, double x, double y);
typedef int (*VSTGUIMouseMovedCallback)(void* user_data, double x, double y, int is_dragging);

// Custom view functions
VSTGUIView* vstgui_custom_view_new(VSTGUIRect rect, void* user_data, VSTGUICustomDrawCallback draw_callback);
void vstgui_custom_view_set_draw_callback(VSTGUIView* view, void* user_data, VSTGUICustomDrawCallback draw_callback);
void vstgui_custom_view_set_mouse_callbacks(VSTGUIView* view, void* user_data, 
                                             VSTGUIMouseDownCallback mouse_down,
                                             VSTGUIMouseUpCallback mouse_up,
                                             VSTGUIMouseMovedCallback mouse_moved);

// Basic view interaction helpers
void vstgui_view_set_mouse_enabled(VSTGUIView* view, int enabled);
void vstgui_view_request_focus(VSTGUIView* view);

// Platform initialization functions
void vstgui_init();
void vstgui_exit();

// UIDescription opaque type
typedef struct VSTGUIUIDescription VSTGUIUIDescription;

// UIDescription controller callback for parameter changes
typedef void (*VSTGUIUIDescriptionControllerCallback)(void* user_data, const char* tag, float value);

// UIDescription functions
VSTGUIUIDescription* vstgui_uidescription_new(const char* xml_path, void* user_data);
VSTGUIUIDescription* vstgui_uidescription_new_from_memory(const char* xml_data, size_t xml_data_len, void* user_data);
void vstgui_uidescription_free(VSTGUIUIDescription* ui_desc);

// Create a view from UIDescription
// Returns nullptr if the view name is not found
VSTGUIView* vstgui_uidescription_create_view(
    VSTGUIUIDescription* ui_desc,
    const char* view_name,
    void* controller_user_data,
    VSTGUIUIDescriptionControllerCallback controller_callback
);

// Get a view by name from UIDescription (already created)
VSTGUIView* vstgui_uidescription_get_view(
    VSTGUIUIDescription* ui_desc,
    const char* view_name
);

// Find a control by tag name in the UI description
VSTGUIControl* vstgui_uidescription_find_control(
    VSTGUIUIDescription* ui_desc,
    const char* tag
);

// Set a control's value by tag
int vstgui_uidescription_set_control_value(
    VSTGUIUIDescription* ui_desc,
    const char* tag,
    float value
);

// Get a control's value by tag
float vstgui_uidescription_get_control_value(
    VSTGUIUIDescription* ui_desc,
    const char* tag
);

#ifdef __cplusplus
}
#endif

