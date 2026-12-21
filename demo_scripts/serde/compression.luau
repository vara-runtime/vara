--!strict
local serde = require("@vara/serde")

local sample = buffer.fromstring([[Lorem ipsum dolor sit amet, consectetur adipiscing elit. Donec pulvinar mauris et lectus blandit maximus. Sed tempor, ante sit amet gravida mattis, lectus tellus pretium nibh, eu fermentum ante magna ut erat. Aenean eget hendrerit nulla, a tincidunt lectus. Suspendisse quis ligula vel eros feugiat fringilla at accumsan diam. Integer sodales tellus at mi gravida aliquam. Vestibulum luctus nisl quis sapien porttitor, eget mollis erat imperdiet. Aenean non ullamcorper erat. Mauris ut urna ultricies, ornare turpis et, elementum erat. Fusce est erat, cursus vitae molestie ut, cursus et tortor. Nullam mollis semper pulvinar. Vivamus efficitur lobortis luctus. Cras semper felis tortor, ut congue libero pharetra sed. Duis finibus nunc dignissim vulputate sodales. Nullam at volutpat justo. Donec a dictum ligula, aliquet pulvinar nisi.

Morbi auctor lectus ut dolor sagittis rhoncus. Maecenas turpis odio, sollicitudin quis fermentum at, vehicula et turpis. Quisque ultrices est vitae dui dapibus lobortis. Ut fermentum condimentum dui, sit amet hendrerit urna. Duis feugiat semper libero in efficitur. Aliquam pulvinar nunc tellus, sit amet ornare dui pharetra ullamcorper. Nunc tempus porttitor dapibus. Vivamus condimentum, lacus quis vehicula vestibulum, tellus justo tempus mauris, vitae efficitur tellus lacus at orci. Praesent efficitur ipsum justo, et accumsan felis imperdiet eu. Integer tempus molestie odio id efficitur. Nam sollicitudin vel erat eu elementum. Nunc lobortis pharetra dolor at dignissim. Proin tortor nulla, suscipit nec erat quis, pharetra vestibulum ligula.

Maecenas volutpat euismod tortor nec aliquam. Sed gravida libero imperdiet pharetra vestibulum. Proin semper tortor quis tortor porta pellentesque. Integer pulvinar tellus sit amet lobortis dapibus. Donec malesuada erat id dolor blandit, a molestie tellus eleifend. Mauris iaculis sem nulla, ut fringilla nibh maximus ut. Morbi non massa blandit nisi eleifend sollicitudin eu eu eros.

Curabitur eget dictum est. Duis tempus, tellus at molestie vestibulum, mauris leo consequat elit, vitae pellentesque nunc lorem ac libero. Ut id purus eget quam lobortis commodo in vitae augue. Nullam nec lacinia sapien. Aenean augue metus, scelerisque eget suscipit eu, egestas sit amet nibh. Vivamus magna elit, tempus sit amet ullamcorper vel, auctor ut sem. Nam tellus sem, tincidunt at est et, vulputate lacinia magna. Nam id commodo elit. Ut molestie, urna non accumsan euismod, magna ligula sagittis neque, ac vehicula nisl ligula sed libero. Integer sit amet elit mauris. Praesent tristique vulputate mauris, vitae mollis lectus dictum nec. In cursus posuere nisi at viverra. Vivamus sed semper ante, quis fringilla turpis. Maecenas sodales at urna.]])

local compressed = serde.Flate.Compress(sample)
local decompressed = serde.Flate.Decompress(compressed)

local raw_size = buffer.len(sample)
local compressed_size = buffer.len(compressed)

print(raw_size)
print(compressed_size)
print(("%.2f%%"):format((compressed_size - raw_size) / math.abs(raw_size) * 100))