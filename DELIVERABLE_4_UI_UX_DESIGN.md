# NEXORA Official Website - UI/UX Design Direction

## 1. Visual Identity

### 1.1 Color Palette
- **Primary Dark:** #0a0f2a (Deep navy)
- **Primary Light:** #1e293b (Slate dark)
- **Accent:** #718cff (Electric blue)
- **Accent Cyan:** #00d4ff
- **Accent Violet:** #a29bfe
- **Success:** #10b981
- **Warning:** #f59e0b
- **Error:** #ef4444
- **Neutral 50:** #f8fafc
- **Neutral 100:** #f1f5f9
- **Neutral 900:** #0f172a

### 1.2 Typography
- **Font Family:** "Inter", system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif
- **Heading Font:** "Geist Sans", "Helvetica Neue", sans-serif
- **Base Font Size:** 16px
- **Base Line Height:** 1.5
- **Heading Scale:** 
  - h1: 3rem (48px)
  - h2: 2rem (32px)
  - h3: 1.5rem (24px)
  - h4: 1.25rem (20px)
  - h5: 1.1rem (18px)
  - h6: 1rem (16px)

### 1.3 Spacing System
- Base unit: 4px
- Scale: 4px, 8px, 12px, 16px, 24px, 32px, 48px, 64px
- Margin/padding used in multiples of base unit

### 1.4 Border Radius
- None: 0px
- Small: 4px
- Medium: 8px (default for cards)
- Large: 12px
- Full: 9999px (for avatars, pills)

### 1.5 Box Shadow
- None: none
- Small: 0 1px 2px 0 rgba(0, 0, 0, 0.05)
- Medium: 0 4px 6px -1px rgba(0, 0, 0, 0.1), 0 2px 4px -1px rgba(0, 0, 0, 0.06)
- Large: 0 10px 15px -3px rgba(0, 0, 0, 0.1), 0 4px 6px -2px rgba(0, 0, 0, 0.05)

## 2. Component Library

### 2.1 Buttons
| Variant | Background | Text Color | Border | Hover | Usage |
|---------|-----------|-----------|--------|-------|-------|
| primary | #718cff | #0f172a | #6b82e6 | #6b82e6 | Primary actions |
| secondary | #f8fafc | #0f172a | #e2e8f0 | #e2e8f0 | Secondary actions |
| outline | #f8fafc | #1e293b | #e2e8f0 | #cbd5e1 | Secondary, destructive |
| destructive | #f87171 | #fafafa | #fc8181 | #fca5a5 | Danger actions |
| ghost | transparent | #1e293b | none | rgba(30, 41, 59, 0.1) | Minimal actions |

### 2.2 Card Component
- Background: #0f172a (dark) or #f8fafc (light)
- Border: 1px solid #334155 (dark) or #e2e8f0 (light)
- Border radius: 8px
- Padding: 16px minimum
- Shadow: 0 1px 2px 0 rgba(0, 0, 0, 0.05)
- Hover: Shadow increases to 0 4px 6px -1px rgba(0, 0, 0, 0.1)

### 2.3 Navigation
- **Desktop:** Horizontal flex container with links
- **Mobile:** Hamburger menu that expands to full width
- **Active link:** Border bottom or background color change
- **Current page:** Active state with border/bg
- **Mobile menu overlay:** Dim background, close button

### 2.4 Form Elements
| Input Type | Border | Focus Border | Background | Shadow |
|------------|--------|------------|------------|--------|
| default | 1px solid #334155 | #718cff | #0f172a | 0 0 0 3px rgba(113, 140, 255, 0.1) |
| dark | 1px solid #334155 | #718cff | #0f172a | same |
| light | 1px solid #cbd5e1 | #718cff | #f8fafc | same |

### 2.5 Header/Headerbar
- Dark mode: #0f172a
- Light mode: #f8fafc
- Shadow: 0 1px 2px 0 rgba(0, 0, 0, 0.05)
- Height: 64px (desktop), 56px (mobile)
- Logo left, nav right (desktop)
- Hamburger menu (mobile)

## 3. Responsive Breakpoints

| Breakpoint | Width | Context |
|------------|-------|---------|
| mobile | ≤480px | Full-width layout, hamburger menu |
| tablet | ≥481px, ≤768px | Two-column layout possible |
| desktop | ≥769px, ≤1024px | Full navigation, card grids |
| wide | ≥1025px | Expanded layouts, extra content |

## 3. Accessibility Requirements

### 3.1 Color Contrast
- Minimum 4.5:1 for normal text
- Minimum 3:1 for large text (≥18pt or ≥14pt bold)
- WCAG AA compliance target

### 3.2 Keyboard Navigation
- Tab order logical and visible
- Focus ring: 2px solid #718cff with 0.25px inset
- Skip links at top of page
- Arrow keys navigate within components

### 3.3 Screen Reader Support
- Semantic HTML elements
- ARIA labels where needed
- Focus visible state
- Meaningful alt text on images
- Proper heading hierarchy (h1-h6)

### 3.3 Motion and Reduced Motion
- Reduced motion preference honored
- Transitions: 150ms ease for most interactions
- No auto-playing animations
- Respect prefers-reduced-motion media query

## 3.3.1 Reduced Motion CSS
```css
@media (prefers-reduced-motion: reduce) {
  *,
  *::before,
  *::after {
    animation-duration: 0s !important;
    transition-duration: 0s !important;
  }
}
```

## 4. Responsive Design Guidelines

### Mobile-First Approach
- Design for 375px width first
- Then scale up to 1440px
- Touch target minimum: 44px × 44px
- Navigation: Hamburger menu on mobile, full desktop on >768px

### Grid System
- 12-column grid on desktop
- 2-column grid on tablet
- 1-column grid on mobile
- Gutters: 16px between columns/gutters

## 5. Iconography
- Use Feather Icons or similar icon set
- Consistent stroke width (2px)
- Monochrome in dark mode, currentColor in light mode
- Icons: home, search, user, setting, menu, mail, lock, unlock, bookmark, git, linkedin, github, twitter, medium

## 5. Motion Design
- Subtle transitions (150ms ease) for state changes
- Page transitions (300ms ease)
- Hover/focus interactions with reduced motion respect
- Loading skeletons with pause-on-hover
- No automatic carousels without user control
- Respect prefers-reduced-motion media query

---

# 5. Page-Specific Design Guidelines

## 5.1 Homepage
- Hero section: Full-width background with gradient
- Features grid: 3-column on desktop, 1-column on mobile
- Call-to-action buttons prominent
- Social proof or trust elements
- Scroll-triggered animations (respect reduced motion)

## 5.2 Authentication Pages
- Minimalist design, focus on form
- Clear error/success messages
- Remember me checkbox with styled toggle
- Forgot password link prominent

## 5.3 Dashboard
- Sidebar navigation (collapsible)
- Main content area with cards/statistics
- User profile dropdown in header
- Breadcrumbs for navigation depth

## 5.4 Admin Panel
- Data tables with column management
- Bulk action checkboxes
- Confirmation modals for destructive actions
- Pagination with page size selector
- Export data functionality

---

# 6. Interaction States

### 6.1 Button States
- Default: Base style
- Hover: Background color change, slight elevation
- Active: Background color darker, pressed effect
- Disabled: Opacity 0.5, cursor not-allowed, disabled styles
- Loading: Spinner in place of text, disabled state

### 6.2 Form States
- Default: Base border/background
- Focus: Border color change, box-shadow, outline-none
- Success: Green border, green text
- Error: Red border, error message below field
- Disabled: Opacity 0.5, cursor not-allowed

### 6.3 Link States
- Default: Underlined or colored text
- Hover: Underline or color change
- Active: Active state during click
- Visited: Different color (if applicable)
- Focus: Outline or border change

---

# 7. Content Strategy

## 6.1 Tone of Voice
- Professional yet approachable
- Technical but accessible
- Confident without boasting
- Inclusive and diverse
- Action-oriented

## 6.2 Voice and Tone by Page
- **Homepage:** Inspiring, forward-looking, "Build Beyond Boundaries"
- **Documentation:** Precise, helpful, example-driven
- **Authentication:** Direct, clear, supportive
- **Admin:** Authoritative, controlled, cautious
- **Error pages:** Helpful, guiding, not technical

## 6.3 Microcopy Guidelines
- Buttons: Action-oriented, concise (max 3 words)
- Error messages: Specific, helpful, solution-oriented
- Success messages: Brief, confirming
- Placeholder text: Instructions, not examples
- Labels: Clear, descriptive, left-aligned for desktop

---

# 7. Content Hierarchy

### Homepage Content Priority:
1. Hero headline + subtitle
2. Primary CTA button
3. Secondary CTA button
4. Feature highlights
5. Social proof/testimonials
6. Logos of companies using NEXORA
7. Download/Call-to-action section
8. Navigation footer

### Documentation Priority:
1. Search/sidebar navigation
2. Current topic content
3. Related articles sidebar
4. Navigation breadcrumbs
4. Page actions (share, copy, print)

---

# 8. SEO Metadata Per Page

### Homepage:
- Title: "NEXORA - The Next Generation Programming Language and Ecosystem"
- Description: "NEXORA is an evolving programming language and developer ecosystem designed to bring together language development, compilation, execution, tooling and cross-platform application development."
- Keywords: "NEXORA, programming language, developer ecosystem, compiler, virtual machine"
- Open Graph title: Same as above
- Open Graph description: Same as above (truncated to 60 chars)
- Open Graph image: /og-image-homepage.png
- Twitter card: summary_large_image

### Documentation Pages:
- Title: "NEXORA - [Topic] - Documentation"
- Description: "NEXORA [topic] documentation and guide"
- Keywords: "NEXORA, [topic], documentation"
- Open Graph: Same structure

### Authentication Pages:
- Title: "NEXORA - [Login/Register]"
- Description: "NEXORA authentication - [Login/Register] with email and password"
- Open Graph: Match title/description

### Admin Pages:
- Title: "NEXORA - Admin - [Page Name]"
- Description: "NEXORA administration - [Page Name]"
- Open Graph: Internal use only

---

# 8. Internationalization (i18n) Considerations

### 8.1 Supported Locales
- en (English) - Primary
- i18n not implemented in Phase 1, planned for Phase 3

### 8.2 i18n Implementation Plan
- Phrase catalog in /locales/ directory
- React i18next or similar library
- Date/number formatting per locale
- Right-to-left (RTL) support not planned for Phase 1
- Date format: MM/DD/YYYY (US) or DD/MM/YYYY (EU) - based on locale

### 8.3 Translation Crowdourcing
- Not planned for Phase 1
- Consider for Phase 3 if resources available

---

# 9. Performance Budgets

### Page Load Targets:
- First Contentful Paint (FCP): < 1.0s
- Largest Contentful Paint (LCP): < 2.5s
- Time to Interactive (TTI): < 3.0s
- Total Blocking Time (TBT): < 200ms
- Cumulative Layout Shift (CLS): < 0.1

### Asset Size Budgets:
- HTML: < 50KB
- CSS: < 20KB (gzip)
- JavaScript: < 100KB (gzip, initial)
- Images: < 500KB total (optimized)
- Fonts: < 100KB (subsets only)

### Monitoring:
- Web Vitals API tracking
- Error tracking (Sentry or similar)
- Performance monitoring (SpeedCurve or similar)
- Accessibility monitoring (Lighthouse CI)

---
*UI/UX Design Direction for NEXORA Official Website. Designed for developer audience with dark-first aesthetic, accessibility, and responsive responsiveness.*