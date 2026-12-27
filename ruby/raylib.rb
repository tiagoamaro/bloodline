# The C adapter owns raylib resources. Array pointers are borrowed for one draw.
module Ray
  ffi_func :bl_open, [:int, :int, :int], :int
  ffi_func :bl_close, [], :void
  ffi_func :bl_begin, [], :void
  ffi_func :bl_end, [:str], :int
  ffi_func :bl_quit, [], :int
  ffi_func :bl_key, [], :str
  ffi_func :bl_hand, [:int], :void
  ffi_func :bl_clicked, [], :int
  ffi_func :bl_held, [], :int
  ffi_func :GetScreenWidth, [], :int
  ffi_func :GetScreenHeight, [], :int
  ffi_func :GetMouseX, [], :int
  ffi_func :GetMouseY, [], :int
  ffi_func :GetTime, [], :double
  ffi_func :bl_box, [:int, :int, :int, :int, :int, :int], :void
  ffi_func :bl_text, [:str, :int, :int, :int, :int, :int], :void
  ffi_func :bl_mark, [:int, :int, :int, :int, :int, :int, :int], :void
  ffi_func :bl_grid, [:int_array, :int_array, :int_array], :void
end
