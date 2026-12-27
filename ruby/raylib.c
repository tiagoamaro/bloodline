#include <raylib.h>
#include <stdint.h>
#include <stddef.h>
#include <math.h>
#include <limits.h>
#include <stdio.h>

enum { MIN_WIDTH = 600, MIN_HEIGHT = 400 };
enum { SCALE = 2, FRAME_RATE = 120, FONT_SIZE = 48, SHEET_SIDE = 3, CELL_COUNT = 8 };
static Font font;
static Texture2D sprites;
static RenderTexture2D target;
static bool hidden;
static const int ink[] = {
    0x394754, 0xff6958, 0x3898c3, 0x88849b, 0x62d5a2, 0xffe5aa, 0xff5849, 0xc896ff,
    0xffa34d, 0xd7b0ff, 0xff7959, 0x5edfff
};
static const char *glyph[] = {".", "#", "~", "^", "*", "o", "@", "+", "*", "@", "/", "~"};

static Color color(int rgb) {
    return GetColor(((unsigned)rgb << 8) | 255);
}

int bl_open(int width, int height, int headless) {
    hidden = headless != 0;
    SetTraceLogLevel(LOG_WARNING);
    SetConfigFlags(hidden ? FLAG_WINDOW_HIDDEN : FLAG_WINDOW_RESIZABLE | FLAG_WINDOW_HIGHDPI);
    InitWindow(width, height, "Bloodline");
    if (!IsWindowReady()) return 0;
    SetExitKey(KEY_NULL);
    SetWindowMinSize(MIN_WIDTH, MIN_HEIGHT);
    if (hidden) target = LoadRenderTexture(width * SCALE, height * SCALE);
    else SetTargetFPS(FRAME_RATE);
    char path[PATH_MAX];
    int length = snprintf(path, sizeof path, "%s/../../assets/sprites.png", GetApplicationDirectory());
    if (length < 0 || (size_t)length >= sizeof path) return 0;
    sprites = LoadTexture(path);
    if (!IsTextureValid(sprites) || (hidden && !IsRenderTextureValid(target))) return 0;
    SetTextureFilter(sprites, TEXTURE_FILTER_BILINEAR);
    font = LoadFontEx("/System/Library/Fonts/Monaco.ttf", FONT_SIZE, NULL, 0);
    if (!IsFontValid(font)) font = GetFontDefault();
    SetTextureFilter(font.texture, TEXTURE_FILTER_BILINEAR);
    return 1;
}

void bl_close(void) {
    if (hidden) UnloadRenderTexture(target);
    UnloadTexture(sprites);
    UnloadFont(font);
    CloseWindow();
}

void bl_begin(void) {
    if (hidden) {
        BeginTextureMode(target);
        BeginMode2D((Camera2D){.zoom = SCALE});
    } else BeginDrawing();
    ClearBackground(color(0x0d1720));
}

int bl_end(const char *path) {
    if (!hidden) {
        EndDrawing();
        return 1;
    }
    EndMode2D();
    EndTextureMode();
    if (!*path) return 1;
    Image image = LoadImageFromTexture(target.texture);
    ImageFlipVertical(&image);
    bool saved = ExportImage(image, path);
    UnloadImage(image);
    return saved;
}

int bl_quit(void) { return WindowShouldClose(); }
int bl_clicked(void) { return IsMouseButtonPressed(MOUSE_BUTTON_LEFT); }
int bl_held(void) { return IsMouseButtonDown(MOUSE_BUTTON_LEFT); }
void bl_hand(int hand) {
    static int previous = 0;
    if (hand != previous) SetMouseCursor(hand ? MOUSE_CURSOR_POINTING_HAND : MOUSE_CURSOR_DEFAULT);
    previous = hand;
}

const char *bl_key(void) {
    static char text[2];
    int key;
    while ((key = GetKeyPressed())) {
        if (IsKeyDown(KEY_LEFT_CONTROL) || IsKeyDown(KEY_RIGHT_CONTROL) ||
            IsKeyDown(KEY_LEFT_SUPER) || IsKeyDown(KEY_RIGHT_SUPER) ||
            IsKeyDown(KEY_LEFT_ALT) || IsKeyDown(KEY_RIGHT_ALT) ||
            IsKeyDown(KEY_LEFT_SHIFT) || IsKeyDown(KEY_RIGHT_SHIFT)) continue;
        switch (key) {
            case KEY_SPACE: return "Space";
            case KEY_ENTER: return "Enter";
            case KEY_ESCAPE: return "Esc";
            case KEY_LEFT: return "Left";
            case KEY_RIGHT: return "Right";
            case KEY_UP: return "Up";
            case KEY_DOWN: return "Down";
            default:
                if ((key >= KEY_A && key <= KEY_Z) ||
                    (key >= KEY_ONE && key <= KEY_THREE) || key == KEY_MINUS) {
                    text[0] = (char)key;
                    return text;
                }
        }
    }
    return "";
}

void bl_box(int x, int y, int w, int h, int rgb, int radius) {
    if (radius == 0) DrawRectangle(x, y, w, h, color(rgb));
    else DrawRectangleRounded((Rectangle){x, y, w, h}, 2.0f * radius / fminf(w, h), 8, color(rgb));
}

void bl_text(const char *s, int x, int y, int size, int rgb, int align) {
    float width = MeasureTextEx(font, s, size, 0).x;
    Vector2 pos = {x - width * align / 2, y - size / 2.0f};
    DrawTextEx(font, s, pos, size, 0, color(rgb));
}

void bl_mark(int id, int x, int y, int w, int h, int art, int aimed) {
    Rectangle dest = {x, y, w, h};
    if (aimed) DrawRectangleRec(dest, color(0xffe5aa));
    else if (art && id > 0 && id <= SHEET_SIDE * SHEET_SIDE) {
        int tile = id - 1;
        float tw = sprites.width / (float)SHEET_SIDE, th = sprites.height / (float)SHEET_SIDE;
        Rectangle src = {tile % SHEET_SIDE * tw, tile / SHEET_SIDE * th, tw, th};
        DrawTexturePro(sprites, src, dest, (Vector2){0}, 0, WHITE);
        return;
    }
    int size = fminf(w * 1.15f, h * 0.83f);
    bl_text(glyph[id], x + w / 2, y + h / 2, size, aimed ? 0x070e16 : ink[id], 1);
}

// A single FFI call draws even the largest board. Layout follows View#board.
void bl_grid(const int64_t *cells, const int64_t *impact, const int64_t *layout) {
    int x = layout[0], y = layout[1], w = layout[2], h = layout[3];
    int width = layout[4], height = layout[5], left = layout[6], top = layout[7];
    int cols = layout[8], rows = layout[9], zoom = layout[10];
    int art = layout[11], cursor = layout[12], flash = layout[13];
    for (int row = 0; row < rows; row++) {
        int py = y + row * h / rows, dy = y + (row + 1) * h / rows - py;
        for (int col = 0; col < cols; col++) {
            int px = x + col * w / cols, dx = x + (col + 1) * w / cols - px;
            int i = (top + row) % height * width + (left + col) % width;
            int id = flash && impact[i] ? CELL_COUNT + impact[i] - 1 : cells[i];
            bool aimed = cursor && col == cols / 2 && row == rows / 2;
            if (!zoom && !aimed) DrawRectangle(px, py, dx, dy, color(ink[id]));
            else bl_mark(id, px, py, dx, dy, art, aimed);
        }
    }
}
