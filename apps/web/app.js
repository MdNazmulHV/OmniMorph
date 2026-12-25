"use strict";

/* OmniMorph browser converter. Everything runs locally with Canvas.
   No file is uploaded anywhere. */

var FORMATS = {
  png: { mime: "image/png", ext: "png", label: "PNG" },
  jpg: { mime: "image/jpeg", ext: "jpg", label: "JPG" },
  webp: { mime: "image/webp", ext: "webp", label: "WebP" }
};

var items = [];
var nextId = 1;

var els = {};
["dropzone", "file-input", "format", "quality", "quality-value", "quality-note",
 "max-width", "convert-all", "download-all", "clear-all", "summary",
 "empty-state", "file-list", "catalog-search", "catalog-category",
 "catalog-status", "catalog-count", "catalog-list", "catalog-total",
 "catalog-live", "catalog-partial"].forEach(function (id) {
  els[id] = document.getElementById(id);
});

function formatBytes(bytes) {
  if (bytes < 1024) return bytes + " B";
  var units = ["KB", "MB", "GB"];
  var value = bytes / 1024;
  var unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value = value / 1024;
    unit += 1;
  }
  return (value >= 100 ? value.toFixed(0) : value.toFixed(1)) + " " + units[unit];
}

function escapeHtml(text) {
  return String(text).replace(/[&<>"']/g, function (ch) {
    return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[ch];
  });
}

function baseName(name) {
  var dot = name.lastIndexOf(".");
  return dot > 0 ? name.slice(0, dot) : name;
}

function settings() {
  var format = FORMATS[els["format"].value] || FORMATS.webp;
  var quality = Math.min(100, Math.max(10, Number(els["quality"].value) || 85));
  var maxWidth = parseInt(els["max-width"].value, 10);
  return {
    format: format,
    quality: quality / 100,
    maxWidth: Number.isFinite(maxWidth) && maxWidth > 0 ? maxWidth : null
  };
}

function addFiles(fileList) {
  var added = 0;
  Array.prototype.forEach.call(fileList, function (file) {
    var item = {
      id: nextId++,
      file: file,
      thumbUrl: null,
      status: "ready",
      error: null,
      resultBlob: null,
      resultUrl: null,
      resultName: null,
      width: null,
      height: null,
      outWidth: null,
      outHeight: null
    };
    if (!file.type || file.type.indexOf("image/") !== 0) {
      item.status = "error";
      item.error = "Not an image file (" + (file.type || "unknown type") + ").";
    } else {
      item.thumbUrl = URL.createObjectURL(file);
    }
    items.push(item);
    added += 1;
  });
  if (added > 0) { render(); convertAll(); }
}

function removeItem(id) {
  var index = items.findIndex(function (item) { return item.id === id; });
  if (index === -1) return;
  var item = items[index];
  if (item.thumbUrl) URL.revokeObjectURL(item.thumbUrl);
  if (item.resultUrl) URL.revokeObjectURL(item.resultUrl);
  items.splice(index, 1);
  render();
}

function clearAll() {
  items.forEach(function (item) {
    if (item.thumbUrl) URL.revokeObjectURL(item.thumbUrl);
    if (item.resultUrl) URL.revokeObjectURL(item.resultUrl);
  });
  items = [];
  render();
}

function loadBitmap(file) {
  if (window.createImageBitmap) {
    return createImageBitmap(file).catch(function () { return loadViaImage(file); });
  }
  return loadViaImage(file);
}

function loadViaImage(file) {
  return new Promise(function (resolve, reject) {
    var url = URL.createObjectURL(file);
    var img = new Image();
    img.onload = function () {
      URL.revokeObjectURL(url);
      resolve(img);
    };
    img.onerror = function () {
      URL.revokeObjectURL(url);
      reject(new Error("Your browser could not decode this image. HEIC and some TIFF files need a different tool."));
    };
    img.src = url;
  });
}

function convertItem(item) {
  var opts = settings();
  item.status = "working";
  item.error = null;
  render();

  return loadBitmap(item.file).then(function (bitmap) {
    var srcWidth = bitmap.width;
    var srcHeight = bitmap.height;
    if (!srcWidth || !srcHeight) throw new Error("Image has no readable dimensions.");
    item.width = srcWidth;
    item.height = srcHeight;

    var scale = 1;
    if (opts.maxWidth && srcWidth > opts.maxWidth) scale = opts.maxWidth / srcWidth;
    var outWidth = Math.max(1, Math.round(srcWidth * scale));
    var outHeight = Math.max(1, Math.round(srcHeight * scale));

    var canvas = document.createElement("canvas");
    canvas.width = outWidth;
    canvas.height = outHeight;
    var ctx = canvas.getContext("2d");
    if (!ctx) throw new Error("Canvas is not available in this browser.");
    if (opts.format.ext === "jpg") {
      ctx.fillStyle = "#ffffff";
      ctx.fillRect(0, 0, outWidth, outHeight);
    }
    ctx.imageSmoothingEnabled = true;
    ctx.imageSmoothingQuality = "high";
    ctx.drawImage(bitmap, 0, 0, outWidth, outHeight);
    if (bitmap.close) bitmap.close();

    return new Promise(function (resolve, reject) {
      canvas.toBlob(function (blob) {
        if (!blob) {
          reject(new Error("Encoding to " + opts.format.label + " failed in this browser."));
          return;
        }
        if (blob.type !== opts.format.mime) {
          reject(new Error("This browser cannot encode " + opts.format.label +
            " (it produced " + (blob.type || "an unknown type") + " instead). Try PNG or JPG."));
          return;
        }
        resolve({ blob: blob, outWidth: outWidth, outHeight: outHeight });
      }, opts.format.mime, opts.format.ext === "png" ? undefined : opts.quality);
    });
  }).then(function (result) {
    if (item.resultUrl) URL.revokeObjectURL(item.resultUrl);
    item.resultBlob = result.blob;
    item.resultUrl = URL.createObjectURL(result.blob);
    item.resultName = baseName(item.file.name) + "." + opts.format.ext;
    item.outWidth = result.outWidth;
    item.outHeight = result.outHeight;
    item.status = "done";
  }).catch(function (err) {
    item.status = "error";
    item.error = err && err.message ? err.message : "Conversion failed.";
  }).then(render);
}

function convertAll(force) {
  var queue = items.filter(function (item) {
    return item.status !== "working" && (force || item.status === "ready");
  });
  var chain = Promise.resolve();
  queue.forEach(function (item) {
    chain = chain.then(function () { return convertItem(item); });
  });
  return chain;
}

function downloadItem(item) {
  if (!item.resultUrl) return;
  var a = document.createElement("a");
  a.href = item.resultUrl;
  a.download = item.resultName;
  document.body.appendChild(a);
  a.click();
  a.remove();
}

function downloadAll() {
  var done = items.filter(function (item) { return item.resultUrl; });
  done.forEach(function (item, index) {
    window.setTimeout(function () { downloadItem(item); }, index * 350);
  });
}

function statusText(item) {
  if (item.status === "working") return { cls: "working", text: "Converting..." };
  if (item.status === "error") return { cls: "err", text: item.error };
  if (item.status === "done") {
    var before = item.file.size;
    var after = item.resultBlob.size;
    var diff = before > 0 ? Math.round(((after - before) / before) * 100) : 0;
    var diffText = diff === 0 ? "same size" : (diff < 0 ? Math.abs(diff) + "% smaller" : diff + "% larger");
    return {
      cls: "ok",
      text: "Converted: " + formatBytes(before) + " to " + formatBytes(after) +
        " (" + diffText + "), " + item.outWidth + " x " + item.outHeight + " px"
    };
  }
  return { cls: "", text: "Ready to convert" };
}

function render() {
  var list = els["file-list"];
  list.innerHTML = "";
  els["empty-state"].style.display = items.length ? "none" : "";

  items.forEach(function (item) {
    var li = document.createElement("li");
    li.className = "file-item";
    var status = statusText(item);
    var dims = item.width ? " - " + item.width + " x " + item.height + " px" : "";
    li.innerHTML =
      (item.thumbUrl
        ? '<img class="thumb" alt="" src="' + item.thumbUrl + '">'
        : '<div class="thumb" aria-hidden="true"></div>') +
      '<div class="file-main">' +
        '<div class="file-name">' + escapeHtml(item.file.name) + "</div>" +
        '<div class="file-meta">' + formatBytes(item.file.size) + dims + "</div>" +
        '<div class="file-status ' + status.cls + '">' + escapeHtml(status.text) + "</div>" +
      "</div>" +
      '<div class="file-buttons">' +
        '<button type="button" class="btn btn-small" data-action="convert" data-id="' + item.id + '"' +
          (item.status === "working" ? " disabled" : "") + ">Convert</button>" +
        (item.resultUrl
          ? '<button type="button" class="btn btn-small btn-primary" data-action="download" data-id="' + item.id + '">Download</button>'
          : "") +
        '<button type="button" class="btn btn-small btn-ghost" data-action="remove" data-id="' + item.id + '">Remove</button>' +
      "</div>";
    list.appendChild(li);
  });

  var doneCount = items.filter(function (item) { return item.status === "done"; }).length;
  var errorCount = items.filter(function (item) { return item.status === "error"; }).length;
  els["convert-all"].disabled = items.length === 0;
  els["download-all"].disabled = doneCount === 0;
  els["clear-all"].disabled = items.length === 0;
  document.body.classList.toggle("has-files", items.length > 0);
  document.body.classList.toggle("has-converted", doneCount > 0);
  els["convert-all"].textContent = items.length ? "Convert " + items.length + (items.length === 1 ? " file" : " files") : "Convert all";
  els["download-all"].textContent = doneCount ? "Download " + doneCount + " converted" : "Download all converted";
  els["summary"].textContent = items.length === 0 ? "" :
    items.length + " file" + (items.length === 1 ? "" : "s") +
    (doneCount ? ", " + doneCount + " converted" : "") +
    (errorCount ? ", " + errorCount + " with errors" : "");
}

function updateQualityState() {
  var isPng = els["format"].value === "png";
  els["quality"].disabled = isPng;
  els["quality-value"].textContent = els["quality"].value;
  els["quality-note"].textContent = isPng
    ? "PNG is lossless, so quality does not apply."
    : "Applies to JPG and WebP. Higher quality means a larger file.";
}

/* Catalog */

var catalogTools = [];

function categoryLabel(category) {
  var labels = {
    image: "Image",
    pdf_docs: "PDF and documents",
    video: "Video",
    audio: "Audio",
    ai_studio: "AI studio",
    mesh_cad: "3D and CAD",
    data_dev: "Data and dev",
    archive_crypto: "Archive and crypto"
  };
  return labels[category] || category;
}

function statusBadge(status) {
  if (status === "live") return '<span class="badge badge-live">Runs in browser</span>';
  if (status === "partial") return '<span class="badge badge-partial">Simpler browser version</span>';
  return '<span class="badge badge-planned">Planned</span>';
}

function renderCatalog() {
  var query = els["catalog-search"].value.trim().toLowerCase();
  var category = els["catalog-category"].value;
  var status = els["catalog-status"].value;

  var filtered = catalogTools.filter(function (tool) {
    if (category && tool.category !== category) return false;
    if (status && tool.status !== status) return false;
    if (!query) return true;
    var haystack = (tool.title + " " + tool.description + " " + tool.slug + " " +
      tool.input_exts.join(" ") + " " + tool.output_exts.join(" ")).toLowerCase();
    return query.split(/\s+/).every(function (word) { return haystack.indexOf(word) !== -1; });
  });

  els["catalog-count"].textContent =
    "Showing " + filtered.length + " of " + catalogTools.length + " registry tools.";
  els["catalog-list"].innerHTML = filtered.map(function (tool) {
    var route = tool.input_exts.length || tool.output_exts.length
      ? escapeHtml(tool.input_exts.join(", ") || "any") + " to " + escapeHtml(tool.output_exts.join(", ") || "any")
      : "";
    return '<li class="catalog-item"><div class="catalog-main">' +
      '<div class="catalog-title">' + escapeHtml(tool.title) + "</div>" +
      '<div class="catalog-desc">' + escapeHtml(tool.description) + "</div>" +
      '<div class="catalog-meta">' + escapeHtml(categoryLabel(tool.category)) +
        (route ? " - " + route : "") + " - " + escapeHtml(tool.slug) + "</div>" +
      "</div>" + statusBadge(tool.status) + "</li>";
  }).join("");
}

function loadCatalog() {
  fetch("catalog.json")
    .then(function (response) {
      if (!response.ok) throw new Error("catalog.json returned " + response.status);
      return response.json();
    })
    .then(function (data) {
      catalogTools = data.tools || [];
      els["catalog-total"].textContent = data.count;
      els["catalog-live"].textContent = data.live_count;
      els["catalog-partial"].textContent = data.partial_count;

      var categories = [];
      catalogTools.forEach(function (tool) {
        if (categories.indexOf(tool.category) === -1) categories.push(tool.category);
      });
      categories.sort();
      categories.forEach(function (category) {
        var option = document.createElement("option");
        option.value = category;
        option.textContent = categoryLabel(category);
        els["catalog-category"].appendChild(option);
      });
      renderCatalog();
    })
    .catch(function (err) {
      els["catalog-count"].textContent =
        "Catalog could not be loaded (" + err.message + "). The converter above still works. " +
        "Serve this folder over HTTP instead of opening the file directly.";
    });
}

/* Wiring */

els["file-input"].addEventListener("change", function () {
  addFiles(els["file-input"].files);
  els["file-input"].value = "";
});

els["dropzone"].addEventListener("click", function (event) {
  if (event.target === els["file-input"]) return;
  if (event.target.tagName !== "LABEL") els["file-input"].click();
});
els["dropzone"].addEventListener("keydown", function (event) {
  if (event.key === "Enter" || event.key === " ") {
    event.preventDefault();
    els["file-input"].click();
  }
});
["dragenter", "dragover"].forEach(function (name) {
  els["dropzone"].addEventListener(name, function (event) {
    event.preventDefault();
    els["dropzone"].classList.add("dragging");
  });
});
["dragleave", "drop"].forEach(function (name) {
  els["dropzone"].addEventListener(name, function (event) {
    event.preventDefault();
    els["dropzone"].classList.remove("dragging");
  });
});
els["dropzone"].addEventListener("drop", function (event) {
  if (event.dataTransfer) addFiles(event.dataTransfer.files);
});
document.addEventListener("dragover", function (event) { event.preventDefault(); });
document.addEventListener("drop", function (event) { event.preventDefault(); });

els["file-list"].addEventListener("click", function (event) {
  var button = event.target.closest("button[data-action]");
  if (!button) return;
  var id = Number(button.getAttribute("data-id"));
  var item = items.find(function (entry) { return entry.id === id; });
  if (!item) return;
  var action = button.getAttribute("data-action");
  if (action === "convert") convertItem(item);
  if (action === "download") downloadItem(item);
  if (action === "remove") removeItem(id);
});

els["convert-all"].addEventListener("click", function () { convertAll(true); });
els["download-all"].addEventListener("click", downloadAll);
els["clear-all"].addEventListener("click", clearAll);
els["format"].addEventListener("change", updateQualityState);
els["quality"].addEventListener("input", updateQualityState);
els["catalog-search"].addEventListener("input", renderCatalog);
els["catalog-category"].addEventListener("change", renderCatalog);
els["catalog-status"].addEventListener("change", renderCatalog);

document.querySelectorAll(".format-chips .chip").forEach(function (chip) {
  chip.addEventListener("click", function () {
    els["format"].value = chip.getAttribute("data-format");
    document.querySelectorAll(".format-chips .chip").forEach(function (c) {
      c.classList.toggle("active", c === chip);
    });
    updateQualityState();
    if (items.length) convertAll(true);
  });
});
document.querySelectorAll("[data-quality]").forEach(function (chip) {
  chip.addEventListener("click", function () {
    els["quality"].value = chip.getAttribute("data-quality");
    document.querySelectorAll("[data-quality]").forEach(function (c) {
      c.classList.toggle("active", c === chip);
    });
    updateQualityState();
    if (items.length) convertAll(true);
  });
});

updateQualityState();
render();
/* Catalog loads only when its panel opens: faster first screen. */

/* App shell: navigation active state. No install, website only. */
(function () {
  var links = document.querySelectorAll(".bottom-nav a");
  if (!links.length || !("IntersectionObserver" in window)) return;
  var observer = new IntersectionObserver(function (entries) {
    entries.forEach(function (entry) {
      if (!entry.isIntersecting) return;
      links.forEach(function (link) {
        link.classList.toggle("active", link.getAttribute("data-nav") === entry.target.id);
      });
    });
  }, { rootMargin: "-40% 0px -55% 0px" });
  ["converter", "catalog", "how"].forEach(function (id) {
    var el = document.getElementById(id);
    if (el) observer.observe(el);
  });
  /* One screen app: nav switches panels, nothing scrolls away. */
  links.forEach(function (link) {
    link.addEventListener("click", function (event) {
      event.preventDefault();
      var target = link.getAttribute("data-nav");
      ["converter", "catalog", "how"].forEach(function (id) {
        document.getElementById(id).classList.toggle("panel-hidden", id !== target);
      });
      links.forEach(function (l) { l.classList.toggle("active", l === link); });
      document.querySelector("main").scrollTop = 0;
      if (target === "catalog" && !window.__catalogLoaded) {
        window.__catalogLoaded = true;
        loadCatalog();
      }
    });
  });
})();

/* Zero-thinking input: paste anywhere, drop anywhere. */
document.addEventListener("paste", function (event) {
  var files = [];
  Array.prototype.forEach.call(event.clipboardData.files || [], function (f) { files.push(f); });
  if (files.length) { event.preventDefault(); addFiles(files); }
});
["dragenter", "dragover"].forEach(function (name) {
  document.addEventListener(name, function (event) {
    event.preventDefault();
    document.body.classList.add("dragging");
  });
});
["dragleave", "drop"].forEach(function (name) {
  document.addEventListener(name, function (event) {
    event.preventDefault();
    document.body.classList.remove("dragging");
  });
});
document.addEventListener("drop", function (event) {
  if (event.dataTransfer && event.dataTransfer.files.length) addFiles(event.dataTransfer.files);
});
