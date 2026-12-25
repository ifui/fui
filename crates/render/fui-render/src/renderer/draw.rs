//! 帧的绘制与呈现。

use super::*;

impl Renderer {
    /// Draws a frame and presents it (offscreen, only into the image).
    ///
    /// Fills the background and [`Self::base_next_frame`] rectangles, then calls `paint`. With
    /// [`Self::damage_next_frame`], `paint` runs once per damaged rectangle, clipped to it. A
    /// change of background, scale or size redraws the whole frame.
    ///
    /// Returns `true` once drawn. Returns `false` without calling `paint` when no presentation
    /// buffer is free; retry at the next refresh, declaring damage, cover and base again.
    pub fn draw(&mut self, user: impl FnMut(&mut Frame<'_>)) -> bool {
        self.draw_frame(false, user)
    }

    /// Draws a frame. On Windows only an application frame may skip presenting an unchanged opaque
    /// window. A system redraw must pass `false`, even if its update rect is already clear.
    #[doc(hidden)]
    pub fn draw_frame(&mut self, _app_frame: bool, mut user: impl FnMut(&mut Frame<'_>)) -> bool {
        let needs_resize = match &self.target {
            Target::Window(window, presenter) => {
                let size = present::surface_size(window);
                let scale = window.scale_factor();
                size.width > 0
                    && size.height > 0
                    && ((size.width, size.height) != presenter.size()
                        || (scale as f32 - self.display).abs() > f32::EPSILON)
            }
            Target::Image(_) => false,
        };
        if needs_resize {
            self.resize();
        }
        let contrast = self.fonts.0.borrow().contrast();
        if contrast != self.contrast {
            self.contrast = contrast;
            self.gamma = gammas_for(contrast);
            self.stale = true;
        }
        if !self.stale
            && self.damage.as_ref().is_some_and(|r| r.area() == 0)
            && match &self.target {
                Target::Window(_, presenter) => presenter.retains(
                    #[cfg(windows)]
                    _app_frame,
                ),
                Target::Image(_) => true,
            }
        {
            (self.damage, self.cover, self.moved) = (None, None, None);
            self.base.clear();
            return true;
        }
        let (w, h) = self.logical_size();
        let bounds = Rect::new(0.0, 0.0, w, h);
        let mut glyphs = self.fonts.0.borrow_mut();
        glyphs.note_scale(self.scale);
        glyphs.new_frame();
        let glyphs = &mut *glyphs;
        let (strokes, gamma) = (&mut self.strokes, &self.gamma);
        let antialias = self.text_antialias;
        let scratch = &mut self.scratch;
        scratch.corners.clear();
        let (scale, transparent) = (self.scale, self.transparent);
        // A frame that keeps alpha has no background: what is not painted stays clear.
        let background = if transparent { 0 } else { self.background };
        let cover = self.cover.take().filter(|_| !transparent).map(|rect| {
            let mut area = rect.to_pixels(scale);
            (area.x0, area.y0, area.x1, area.y1) =
                (area.x0 + 1, area.y0 + 1, area.x1 - 1, area.y1 - 1);
            Covered::new(area, [0.0; 4])
        });
        let declared = self.damage.take();
        let moved = self.moved.take().filter(|_| !self.stale);
        let requested = declared.filter(|_| !self.stale);
        let history = &self.history;
        let based: &[(IRect, u32)] = if transparent { &[] } else { &self.base };
        let (pending, threads) = (&mut self.pending, self.threads);
        let threads_for = |pixels: usize| thread_count(threads, pixels);
        // Returns what it painted, `None` for the whole canvas.
        let wallpaper = if transparent {
            None
        } else {
            self.wallpaper.as_deref()
        };
        let (wall_map, wall_span) = (&mut self.wall_map, &mut self.wall_span);
        let (wall_rects, row, seam) = (&mut self.wall_rects, &mut self.row, &mut self.seam);
        let mut paint = |mut canvas: Canvas<'_>, age: Option<u32>| {
            let all = IRect::new(0, 0, canvas.width as i32, canvas.height as i32);
            canvas.alpha = transparent;
            if let Some(wallpaper) = wallpaper {
                let size = (canvas.width, canvas.height);
                if (wall_map.0.len(), wall_map.1.len()) != size || wall_span.1 != scale {
                    *wall_span = (wallpaper.map(size, scale, wall_map), scale);
                }
            }
            let wall = wallpaper.map(|wallpaper| Wall {
                px: &wallpaper.px,
                width: wallpaper.width,
                xmap: &wall_map.0,
                ymap: &wall_map.1,
                span: wall_span.0,
                keep: wallpaper.keep(),
            });
            // The image shows through the background and the base layer.
            let tinted = |argb: u32| wall.map(|wall| wall.tinted(Color::hex(argb & 0x00ff_ffff)));
            // Draws the frame onto `canvas`, already cleared to what lies under it.
            let mut draw = |canvas: Canvas<'_>| {
                let mut frame = Frame {
                    pending: (canvas.threads > 1).then_some(&mut *pending),
                    canvas,
                    glyphs: &mut *glyphs,
                    strokes: &mut *strokes,
                    scratch: &mut *scratch,
                    gamma,
                    antialias,
                    opaque: !transparent,
                    scale,
                    bounds,
                    limit: all,
                    shift: (0, 0),
                    opacity: 1.0,
                    background,
                    based,
                    toward: None,
                    wall,
                };
                user(&mut frame);
                frame.flush();
            };
            // An `age`-frames-old buffer needs the later changes; unknown or too old redraws all.
            let total = i64::from(all.x1) * i64::from(all.y1);
            let plan = requested
                .and_then(|damage| plan(damage, moved, age, wall.is_some(), all, history))
                .filter(|(r, _)| r.area() * 10 < total * PARTIAL_LIMIT);
            if let Some((region, moved)) = plan {
                let mut painted = Region::EMPTY;
                if let Some((rect, by)) = moved {
                    canvas.threads = threads_for(rect.pixels());
                    canvas.move_rect(rect, by, seam);
                    painted.add(rect);
                }
                for &rect in region.iter() {
                    let rect = rect.intersect(all);
                    if rect.is_empty() {
                        continue;
                    }
                    painted.add(rect);
                    let mut canvas = canvas.limited(rect);
                    canvas.threads = threads_for(rect.pixels());
                    if transparent {
                        // Clearing the pixels, not blending the background into them.
                        canvas.clear(rect);
                    } else {
                        let fill = tinted(background);
                        canvas.rect(rect, background | 0xff00_0000, rect, cover, fill);
                    }
                    for &(area, color) in based {
                        canvas.rect(area, color, rect, None, tinted(color));
                    }
                    draw(canvas);
                }
                return Some(painted);
            }

            canvas.threads = threads_for(all.pixels());
            // With the image, the buffer is still written once.
            if let Some(fill) = tinted(background) {
                let (wall, k) = (fill.wall, fill.k);
                wall_rects.clear();
                wall_rects.extend(based.iter().filter_map(|&(r, c)| Some((r, tinted(c)?.k))));
                if based.is_empty() && cover.is_some() {
                    canvas.rect(all, k, all, cover, Some(fill));
                } else {
                    // Where the image does not reach, fill as without it first.
                    if wall.span != all {
                        canvas.fill_layered(background, based);
                    }
                    canvas.wall_layered(wall, k, wall_rects, row);
                }
            } else if based.is_empty() {
                canvas.fill_except(background, cover);
            } else {
                canvas.fill_layered(background, based);
            }
            draw(canvas);
            None
        };

        // A presenter that finds no buffer returns without painting.
        let mut ran = false;
        let drawn = match &mut self.target {
            Target::Window(window, presenter) => presenter.frame(|canvas, age| {
                ran = true;
                let painted = paint(canvas, age);
                window.pre_present_notify();
                painted
            }),
            Target::Image(images) => {
                let k = (images.last + 1) % images.images.len();
                let drawn = images.drawn[k];
                let age = (drawn != 0).then(|| (images.serial + 1 - drawn) as u32);
                let image = &mut images.images[k];
                let (w, h) = (image.width as usize, image.height as usize);
                ran = true;
                let _ = paint(Canvas::new(&mut image.pixels, w, h, w), age);
                images.serial += 1;
                (images.drawn[k], images.last) = (images.serial, k);
                true
            }
        };
        self.base.clear();
        if drawn && ran {
            self.history.rotate_right(1);
            self.history[0] = requested.map(|damage| Change { damage, moved });
            self.stale = false;
        } else if drawn {
            // Nothing of this frame reached a buffer: the next one draws everything.
            self.stale = true;
        }
        drawn
    }
}

impl Renderer {
    /// Draws a `width` × `height` (logical pixels) image on a transparent background, at the
    /// current scale, such as an icon for a system menu; returns premultiplied pixels.
    ///
    /// The canvas keeps alpha, so the frame is drawn once.
    ///
    /// # Examples
    ///
    /// ```
    /// use fui_render::{Color, Rect, Renderer};
    ///
    /// let Ok(mut renderer) = Renderer::offscreen(10.0, 10.0, 2.0, Color::hex(0xffffff)) else {
    ///     return;
    /// };
    /// let icon = renderer.draw_transparent(16.0, 16.0, |frame| {
    ///     frame.rounded(Rect::new(2.0, 2.0, 12.0, 12.0), 3.0, Color::hex(0x2563eb));
    /// });
    /// assert_eq!((icon.width, icon.height), (32, 32));
    /// assert_eq!(icon.pixels[0] >> 24, 0);
    /// ```
    pub fn draw_transparent(
        &mut self,
        width: f32,
        height: f32,
        mut paint: impl FnMut(&mut Frame<'_>),
    ) -> Snapshot {
        let (w, h) = (
            (width * self.scale).round().max(0.0) as usize,
            (height * self.scale).round().max(0.0) as usize,
        );
        // Clear, and drawn once: the canvas keeps alpha.
        let mut pixels = vec![0; w * h];
        let mut glyphs = self.fonts.0.borrow_mut();
        glyphs.note_scale(self.scale);
        glyphs.new_frame();
        let bounds = Rect::new(0.0, 0.0, width, height);
        {
            let mut canvas = Canvas::new(&mut pixels, w, h, w);
            canvas.alpha = true;
            canvas.threads = thread_count(self.threads, w * h);
            let mut frame = Frame {
                pending: (canvas.threads > 1).then_some(&mut self.pending),
                canvas,
                glyphs: &mut glyphs,
                strokes: &mut self.strokes,
                scratch: &mut self.scratch,
                gamma: &self.gamma,
                antialias: self.text_antialias,
                opaque: false,
                scale: self.scale,
                bounds,
                limit: IRect::new(0, 0, w as i32, h as i32),
                shift: (0, 0),
                opacity: 1.0,
                background: 0,
                based: &[],
                toward: None,
                wall: None,
            };
            paint(&mut frame);
            frame.flush();
        }
        Snapshot {
            pixels,
            width: w as u32,
            height: h as u32,
        }
    }
}
