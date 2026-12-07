package org.flattracker.api;

import org.flattracker.api.Dtos.*;
import org.springframework.http.HttpStatus;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PathVariable;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RequestParam;
import org.springframework.web.bind.annotation.RestController;
import org.springframework.web.server.ResponseStatusException;

import java.util.List;

@RestController
@RequestMapping("/api")
public class ProjectController {
    static final int MAX_PAGE_SIZE = 100;
    private final ProjectRepository repo;

    public ProjectController(ProjectRepository repo) {
        this.repo = repo;
    }

    @GetMapping("/areas")
    public List<AreaSummary> areas() {
        return repo.areas();
    }

    @GetMapping("/projects")
    public Page<ProjectSummary> projects(@RequestParam(required = false) String area,
                                         @RequestParam(required = false) String developer,
                                         @RequestParam(required = false) String status,
                                         @RequestParam(defaultValue = "0") int page,
                                         @RequestParam(defaultValue = "20") int size) {
        return repo.search(area, developer, status, clampPage(page), clampSize(size));
    }

    @GetMapping("/projects/{reraNumber}")
    public ProjectDetail project(@PathVariable String reraNumber) {
        return repo.detail(reraNumber)
                .orElseThrow(() -> new ResponseStatusException(HttpStatus.NOT_FOUND, "No project " + reraNumber));
    }

    static int clampPage(int page) {
        return Math.max(page, 0);
    }

    static int clampSize(int size) {
        return Math.min(Math.max(size, 1), MAX_PAGE_SIZE);
    }
}
